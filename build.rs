fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=proto/aura.proto");
    println!("cargo:rerun-if-changed=proto/anima.proto");

    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let is_ssr = std::env::var("CARGO_FEATURE_SSR").is_ok();

    if is_ssr && target_arch != "wasm32" {
        let protos: Vec<&str> = ["proto/aura.proto", "proto/anima.proto"]
            .into_iter()
            .filter(|p| std::path::Path::new(p).exists())
            .collect();

        if !protos.is_empty() {
            tonic_build::configure()
                .build_server(true)
                .build_client(true)
                .compile_protos(&protos, &["proto"])?;
        }
    }

    Ok(())
}
