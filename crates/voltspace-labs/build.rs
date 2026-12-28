fn main() {
    // Let libtest display skipped external checks. Do not embed the path or run
    // the configured executable at build time.
    println!("cargo::rerun-if-env-changed=VOLTSPACE_NGSPICE");
    println!("cargo::rustc-check-cfg=cfg(ngspice_configured)");
    if std::env::var_os("VOLTSPACE_NGSPICE").is_some() {
        println!("cargo::rustc-cfg=ngspice_configured");
    }
}
