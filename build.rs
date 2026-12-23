fn main() {
    println!("cargo:rerun-if-changed=elf.rc");
    println!("cargo:rerun-if-changed=assets/elf.ico");
    embed_resource::compile("elf.rc", embed_resource::NONE)
        .manifest_required()
        .expect("Windows SDK resource compiler");
}
