fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../../assets/icon.ico");
    r.set("ProductName", "WorldBox 2");
    r.set("FileDescription", "WorldBox 2");
    r.compile().expect("icon and version of the program");
}
