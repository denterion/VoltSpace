use super::*;
use std::{fs, io::Read, path::Path};
use voltspace_circuit::spec::Geometry;
use voltspace_core::{Error, Result};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    part: Spec,
    asset: Option<String>,
}

fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    if !path.symlink_metadata()?.file_type().is_file() {
        return Err(Error::Invalid("expected regular file"));
    }
    let mut bytes = vec![];
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(Error::Invalid("oversize component asset"));
    }
    Ok(bytes)
}
fn local(dir: &Path, file: &str, ext: &[&str]) -> Result<Vec<u8>> {
    if file.len() > 128
        || file.starts_with('.')
        || !file
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
        || !ext.iter().any(|e| file.ends_with(e))
    {
        return Err(Error::Invalid("expected adjacent local asset"));
    }
    read(&dir.join(file), 4 * 1024 * 1024)
}
fn geometry(dir: &Path, file: &str) -> Result<Geometry> {
    let bytes = local(dir, file, &[".gltf", ".glb"])?;
    let bad =
        || Error::Invalid("glTF: expected one static indexed or unindexed triangle primitive");
    let gltf = gltf::Gltf::from_slice(&bytes).map_err(|e| Error::Json(e.to_string()))?;
    if gltf.meshes().len() != 1
        || gltf.buffers().len() != 1
        || gltf.animations().len() != 0
        || gltf.skins().len() != 0
    {
        return Err(bad());
    }
    let buffer = gltf.buffers().next().ok_or_else(bad)?;
    let data = match buffer.source() {
        gltf::buffer::Source::Bin => gltf.blob.as_deref().ok_or_else(bad)?.to_vec(),
        gltf::buffer::Source::Uri(uri) => local(dir, uri, &[".bin"])?,
    };
    if buffer.length() > data.len()
        || gltf
            .views()
            .any(|v| v.offset().saturating_add(v.length()) > buffer.length())
    {
        return Err(bad());
    }
    let mesh = gltf.meshes().next().ok_or_else(bad)?;
    let mut parts = mesh.primitives();
    let primitive = parts.next().ok_or_else(bad)?;
    if parts.next().is_some() || primitive.mode() != gltf::mesh::Mode::Triangles {
        return Err(bad());
    }
    let pos = primitive.get(&gltf::Semantic::Positions).ok_or_else(bad)?;
    use gltf::accessor::{DataType, Dimensions};
    if pos.data_type() != DataType::F32
        || pos.dimensions() != Dimensions::Vec3
        || pos.count() > 4096
    {
        return Err(bad());
    }
    if let Some(ix) = primitive.indices()
        && (!matches!(ix.data_type(), DataType::U8 | DataType::U16 | DataType::U32)
            || ix.dimensions() != Dimensions::Scalar)
    {
        return Err(bad());
    }
    for a in std::iter::once(pos).chain(primitive.indices()) {
        let v = a.view().ok_or_else(bad)?;
        let stride = v.stride().unwrap_or(a.size());
        if a.sparse().is_some()
            || !(3..=24576).contains(&a.count())
            || stride < a.size()
            || stride > 252
            || a.offset()
                .saturating_add((a.count() - 1) * stride + a.size())
                > v.length()
        {
            return Err(bad());
        }
    }
    let reader = primitive.reader(|_| Some(data.as_slice()));
    let mut vertices: Vec<_> = reader.read_positions().ok_or_else(bad)?.collect();
    let indices = if primitive.indices().is_some() {
        reader.read_indices().ok_or_else(bad)?.into_u32().collect()
    } else {
        (0..vertices.len() as u32).collect()
    };
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for v in &vertices {
        for i in 0..3 {
            min[i] = min[i].min(v[i]);
            max[i] = max[i].max(v[i]);
        }
    }
    let size = (0..3).map(|i| max[i] - min[i]).fold(0., f32::max);
    if !size.is_finite() || size <= 0. {
        return Err(bad());
    }
    for v in &mut vertices {
        for i in 0..3 {
            v[i] = (v[i] - min[i]) / size - 0.5;
        }
    }
    let mesh = Geometry { vertices, indices };
    mesh.validate()?;
    Ok(mesh)
}
pub fn import_file(path: &Path) -> Result<Spec> {
    let raw = read(path, 65536)?;
    let Manifest {
        version,
        mut part,
        asset,
    } = serde_json::from_slice(&raw).map_err(|e| Error::Json(e.to_string()))?;
    if version != 1 || part.id.starts_with("vs.") || part.mesh.is_some() {
        return Err(Error::Invalid(
            "catalog version, reserved id or inline asset",
        ));
    }
    part.validate()?;
    if let Some(file) = asset {
        part.mesh = Some(geometry(
            path.parent().ok_or(Error::Invalid("folder"))?,
            &file,
        )?);
    }
    Ok(part)
}
/// Atomic reload. An invalid or duplicate item leaves the previous catalog intact.
pub fn load_folder(dir: &Path) -> Result<Vec<Spec>> {
    let mut out = builtins().to_vec();
    if !dir.try_exists()? {
        return Ok(out);
    }
    let mut paths = Vec::new();
    for file in fs::read_dir(dir)? {
        let path = file?.path();
        if path.extension().is_some_and(|x| x == "json") {
            paths.push(path);
        }
        if paths.len() > 128 {
            return Err(Error::Invalid("max 128 custom parts"));
        }
    }
    paths.sort();
    for path in paths {
        let part =
            import_file(&path).map_err(|e| Error::Json(format!("{} · {e}", path.display())))?;
        if out.iter().any(|s| s.id == part.id) {
            return Err(Error::Json(format!("duplicate id {}", part.id)));
        }
        out.push(part);
    }
    Ok(out)
}
