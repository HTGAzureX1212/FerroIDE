// rust-embed compiles the asset file list into the crate, so adding or
// removing files under `assets/` must rebuild it.
fn main() {
    println!("cargo:rerun-if-changed=assets");
}
