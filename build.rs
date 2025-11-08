use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let shader_src_dir = Path::new("src/vulkan/shaders");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap()); // Cargo's build output dir

    let spirv_out_dir = out_dir.join("spirv");
    std::fs::create_dir_all(&spirv_out_dir).unwrap();

    for entry in std::fs::read_dir(shader_src_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("slang") {
            let file_name = path.file_name().unwrap();
            let output_path = shader_src_dir.join(file_name).with_extension("spv");

            let status = Command::new("C:\\VulkanSDK\\1.4.321.1\\Bin\\slangc.exe") // or the path to slang compiler
                .arg(&path)
                .arg("-target")
                .arg("spirv")
                .arg("-profile")
                .arg("spirv_1_4")
                .arg("-emit-spirv-directly")
                .arg("-fvk-use-entrypoint-name")
                .arg("-entry")
                .arg("vertMain")
                .arg("-entry")
                .arg("fragMain")
                .arg("-entry")
                .arg("compMain")
                .arg("-o")
                .arg(&output_path)
                .status()
                .expect("Failed to execute Slang compiler");

            assert!(status.success(), "Failed to compile shader: {:?}", path);

            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}
