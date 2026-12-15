use std::{env, fs, path::PathBuf};

use protox::prost::Message;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Generate the descriptor in Rust so contributors do not need protoc.
    const FILE: &str = "bellwake/v1/game.proto";
    println!("cargo:rerun-if-changed=proto");
    let descriptor = protox::compile([FILE], ["proto"])?;
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("game.bin");
    fs::write(&path, descriptor.encode_to_vec())?;
    connectrpc_build::Config::new()
        .descriptor_set(path)
        .files(&[FILE])
        .emit_rerun_directives(false)
        .include_file("_connectrpc.rs")
        .compile()?;
    Ok(())
}
