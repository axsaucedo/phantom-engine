fn main() {
    if std::env::var_os("CARGO_FEATURE_LUA").is_some() {
        println!("cargo::rustc-link-search=/opt/homebrew/opt/luajit/lib");
        println!("cargo::rustc-link-lib=static=luajit-5.1");
    }
    if std::env::var_os("CARGO_FEATURE_JS").is_some() {
        println!("cargo::rustc-link-lib=framework=JavaScriptCore");
    }
}
