use super::*;
const AIR: Medium = Medium::VACUUM;
fn near(actual: f64, expected: f64, tol: f64) {
    println!(
        "value={actual:e} exact={expected:e} abs={:e} rel={:e}",
        (actual - expected).abs(),
        ((actual - expected) / expected).abs()
    );
    assert!((actual - expected).abs() <= tol * expected.abs())
}
#[test]
fn coulomb_plates_and_singularities() {
    let m = Medium {
        eps_r: 2.,
        mu_r: 3.,
    };
    let q = Source::Charge {
        at: V::zeros(),
        coulomb: 1e-9,
    };
    near(q.at(2. * V::x(), m).unwrap().e.x, 1.123443974, 1e-8);
    assert!(q.at(V::zeros(), m).is_err());
    let plates = Source::Plates {
        center: V::zeros(),
        gap: 0.01,
        volts: 5.,
    };
    assert_eq!(plates.at(V::zeros(), m).unwrap().e, 500. * V::z());
    assert_eq!(plates.at(V::z(), m).unwrap().e, V::zeros());
    assert!(plates.at(0.005 * V::z(), m).is_err());
}
#[test]
fn openstax_12_5_opposing_loops() {
    let pair = [
        Source::Loop {
            center: -0.25 * V::z(),
            radius: 0.5,
            amps: 0.01,
        },
        Source::Loop {
            center: 0.75 * V::z(),
            radius: 1.,
            amps: -0.01,
        },
    ];
    near(
        superpose(&pair, V::zeros(), AIR).unwrap().b.z,
        5.77e-9,
        0.001,
    );
}
#[test]
fn biot_savart_and_windings() {
    let p = V::x();
    let w = Source::Wire {
        axis: V::z(),
        at: V::zeros(),
        amps: 1.,
    };
    near(w.at(p, AIR).unwrap().b.y, 2e-7, 1e-12);
    let path = Source::Path {
        vertices: vec![-V::z(), V::z()],
        amps: 1.,
    };
    near(path.at(p, AIR).unwrap().b.y, 2_f64.sqrt() * 1e-7, 1e-12);
    assert!(path.at(V::zeros(), AIR).is_err());
    let vertices = (0..=1024)
        .map(|i| {
            let a = TAU * i as f64 / 1024.;
            V::new(a.cos(), a.sin(), 0.)
        })
        .collect();
    let circle = Source::Path { vertices, amps: 1. };
    let ring = Source::Loop {
        center: V::zeros(),
        radius: 1.,
        amps: 1.,
    };
    let off = V::new(0.5, 0., 0.3);
    assert!((circle.at(off, AIR).unwrap().b - ring.at(off, AIR).unwrap().b).norm() < 5e-12);
    let sol = Source::Solenoid {
        center: V::zeros(),
        radius: 0.1,
        length: 1.,
        turns: 200,
        amps: 1.,
    };
    near(
        sol.at(V::zeros(), AIR).unwrap().b.z,
        solenoid_axis(0., 0.1, 1., 200, 1., 1.).unwrap(),
        1e-6,
    );
    near(
        linkage(&[ring], AIR, &[(V::zeros(), V::z() * 1e-6)], 2).unwrap(),
        MU0 * 1e-6,
        1e-12,
    );
}
#[test]
fn fenics_polynomial_and_material_scaling() {
    let m = Medium {
        eps_r: 4.,
        mu_r: 5.,
    };
    let exact = |x: f64, y: f64| 1. + x * x + 2. * y * y;
    let p = Square::sample(32, 1., m, exact, |_, _| -6. * EPS0 * 4.).unwrap();
    let u = Electrostatic.solve(&p).unwrap();
    near(u.value(16, 16).unwrap(), 1.75, 1e-8);
    near(Electrostatic.electric(&u, 16, 16).unwrap().y, -2., 1e-7);
    let p = Square::sample(32, 1., m, exact, |_, _| -6. / (5. * MU0)).unwrap();
    let a = Magnetostatic.solve(&p).unwrap();
    near(Magnetostatic.magnetic(&a, 16, 16).unwrap().x, 2., 1e-7);
    near(Magnetostatic.magnetic(&a, 16, 16).unwrap().y, -1., 1e-7);
}
#[test]
fn refinement_and_error_estimator() {
    let mut last: Option<Grid> = None;
    for n in [8, 16, 32, 64] {
        let p = Square::sample(
            n,
            1.,
            AIR,
            |_, _| 0.,
            |x, y| 2. * PI * PI * EPS0 * (PI * x).sin() * (PI * y).sin(),
        )
        .unwrap();
        let g = Electrostatic.solve(&p).unwrap();
        let error = g.value(n / 2, n / 2).unwrap() - 1.;
        println!(
            "n={n} error={error:.10} residual={:.2e}",
            g.relative_residual
        );
        if let Some(coarse) = last {
            near(g.fine_error(&coarse).unwrap(), error, 0.012);
            near((coarse.value(n / 4, n / 4).unwrap() - 1.) / error, 4., 0.01);
        }
        last = Some(g)
    }
    assert!(Square::sample(0, 1., AIR, |_, _| 0., |_, _| 0.).is_err());
}
#[test]
fn reciprocity_lenz_and_load() {
    let core = Core {
        area_m2: 1e-4,
        path_m: 0.1,
        gap_m: 0.0009,
        mu_r: 1000.,
    };
    near(core.induction(100.).unwrap(), 0.125663706, 1e-8);
    let t = core.windings(100, 50, 1.).unwrap();
    let [l1, l2, m] = t.inductances();
    near(m / l1, 0.5, 1e-12);
    near(m / l2, 2., 1e-12);
    assert_eq!(t.flux([1., 0.]).unwrap()[1], t.flux([0., 1.]).unwrap()[0]);
    near(induced_emf(0., m, 0.001).unwrap(), -0.62831853, 1e-8);
    let step = t.loaded([0.; 2], 1., 10., 0.001).unwrap();
    assert!(step.secondary_amps < 0.);
    near(step.secondary_emf, step.secondary_amps * 10., 1e-12);
    near(step.primary_volts, -2. * step.secondary_emf, 1e-12);
    assert!(Transformer::new(1., 1., 1.01).is_err());
}
