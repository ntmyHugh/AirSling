fn main() {
    println!("cargo:rerun-if-changed=assets/airsling.rc");
    println!("cargo:rerun-if-changed=assets/airsling.ico");
    println!("cargo:rerun-if-changed=assets/airsling.manifest");
    embed_resource::compile("assets/airsling.rc", embed_resource::NONE)
        .manifest_required()
        .expect("no se pudieron compilar los recursos de AirSling");
}
