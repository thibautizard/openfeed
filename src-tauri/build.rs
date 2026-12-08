fn main() {
    // sqlx::migrate! embarque les migrations à la compilation : recompiler si elles changent.
    println!("cargo:rerun-if-changed=migrations");
    tauri_build::build()
}
