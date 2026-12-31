//! Component catalog and factories.
mod import;
pub mod sensor;
pub use import::{import_file, load_folder};
pub use voltspace_circuit::spec::{Category, Package, Spec};
use voltspace_circuit::{Component, ComponentDefinition, Parameter, Terminal};
use voltspace_core::Id;

pub fn make(
    definition: ComponentDefinition,
    name: String,
    nodes: [Id; 2],
    value_si: f64,
) -> Component {
    Component {
        id: Id::new_v4(),
        name,
        definition,
        spec: None,
        wiper: None,
        terminals: nodes
            .map(|node| Terminal {
                id: Id::new_v4(),
                node,
            })
            .to_vec(),
        parameter: Parameter { value_si },
    }
}
pub fn unit(definition: ComponentDefinition) -> &'static str {
    definition.unit().unwrap_or("—")
}

pub fn builtins() -> &'static [Spec] {
    static DATA: std::sync::LazyLock<Vec<Spec>> = std::sync::LazyLock::new(|| {
        let specs: Vec<Spec> =
            serde_json::from_str(include_str!("../../../assets/components/catalog.json"))
                .expect("embedded component catalog");
        let mut keys = std::collections::BTreeSet::new();
        for spec in &specs {
            spec.validate().expect("valid built-in component");
            assert!(keys.insert(&spec.id));
        }
        specs
    });
    &DATA
}
/// Legacy documents store just the DC kind. Catalog instances embed a portable snapshot.
pub fn spec(c: &Component) -> &Spec {
    c.spec.as_deref().unwrap_or_else(|| {
        let key = match c.definition {
            ComponentDefinition::Resistor => "vs.resistor",
            ComponentDefinition::VoltageSource => "vs.dc-voltage",
            ComponentDefinition::CurrentSource => "vs.dc-current",
            ComponentDefinition::Led => "vs.led",
            ComponentDefinition::Capacitor => "vs.capacitor",
            _ => unreachable!("validated component requires a spec"),
        };
        builtins()
            .iter()
            .find(|s| s.id == key)
            .expect("legacy descriptor")
    })
}
pub fn instantiate(spec: &Spec, name: String, nodes: Vec<Id>) -> Component {
    Component {
        id: Id::new_v4(),
        name,
        definition: spec.model,
        spec: Some(Box::new(spec.clone())),
        parameter: Parameter {
            value_si: spec.nominal,
        },
        terminals: nodes
            .into_iter()
            .map(|node| Terminal {
                id: Id::new_v4(),
                node,
            })
            .collect(),
        wiper: (spec.model == ComponentDefinition::Potentiometer).then_some(0.5),
    }
}
/// Four bands: two significant digits, multiplier, 5% tolerance.
/// Do not silently round a value that the code cannot represent.
pub fn bands(ohms: f64) -> Option<[usize; 4]> {
    if !ohms.is_finite() || ohms <= 0. {
        return None;
    }
    for exp in -2..=9 {
        let n = ohms / 10_f64.powi(exp);
        if (10. ..=99.).contains(&n.round()) && (n - n.round()).abs() < 1e-8 {
            let digits = n.round() as usize;
            return Some([
                digits / 10,
                digits % 10,
                match exp {
                    -1 => 10,
                    -2 => 11,
                    i => i as usize,
                },
                10,
            ]);
        }
    }
    None
}
pub const BAND_RGB: [[u8; 3]; 12] = [
    [20, 18, 16],
    [101, 48, 22],
    [207, 24, 24],
    [245, 100, 10],
    [247, 207, 18],
    [25, 137, 62],
    [18, 82, 199],
    [139, 53, 176],
    [125, 129, 130],
    [244, 243, 235],
    [202, 159, 61],
    [185, 193, 201],
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::fs;
    #[test]
    fn exact_resistor_codes() {
        assert_eq!(bands(1000.), Some([1, 0, 2, 10]));
        assert_eq!(bands(330.), Some([3, 3, 1, 10]));
        assert_eq!(bands(4.7), Some([4, 7, 10, 10]));
        assert_eq!(bands(0.47), Some([4, 7, 11, 10]));
        assert_eq!(bands(123.4), None);
        assert_eq!(bands(0.), None);
    }
    #[test]
    fn portable_import_and_invalid_assets() {
        let folder = std::env::temp_dir().join(format!("vslib-{}", Id::new_v4()));
        fs::create_dir(&folder).unwrap();
        let desc = folder.join("part.json");
        let data = include_bytes!("../../../assets/models/axial.glb");
        let raw = include_str!("../../../assets/components/r470.example.json");
        fs::write(&desc, raw).unwrap();
        fs::write(folder.join("axial.glb"), data).unwrap();
        let first = import_file(&desc).unwrap();
        assert_eq!(first.mesh.as_ref().unwrap().vertices.len(), 512);
        assert_eq!(load_folder(&folder).unwrap().len(), builtins().len() + 1);
        fs::write(folder.join("duplicate.json"), raw).unwrap();
        assert!(load_folder(&folder).is_err());
        let glb = gltf::binary::Glb::from_slice(data).unwrap();
        let mut document: Value = serde_json::from_slice(&glb.json).unwrap();
        document["buffers"][0]["uri"] = Value::from("axial.bin");
        fs::write(folder.join("axial.gltf"), document.to_string()).unwrap();
        fs::write(folder.join("axial.bin"), glb.bin.unwrap()).unwrap();
        fs::write(&desc, raw.replace("axial.glb", "axial.gltf")).unwrap();
        assert_eq!(first, import_file(&desc).unwrap());
        fs::write(folder.join("axial.bin"), [1, 2, 3]).unwrap();
        assert!(import_file(&desc).is_err());
        for invalid in [
            raw.replace("axial.glb", "../axial.glb"),
            raw.replace("lab.r470", "vs.resistor"),
            raw.replace("Resistor\"", "UnknownEngine\""),
            raw.replace("GPL-3.0-only", ""),
            raw.replace("Ω", "H"),
        ] {
            fs::write(&desc, &invalid).unwrap();
            assert!(import_file(&desc).is_err(), "{invalid}");
        }
        for f in [
            "part.json",
            "axial.glb",
            "axial.gltf",
            "axial.bin",
            "duplicate.json",
        ] {
            fs::remove_file(folder.join(f)).unwrap();
        }
        fs::remove_dir(folder).unwrap();
    }
}
