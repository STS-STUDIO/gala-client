fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let is_dev = std::env::var_os("CARGO_FEATURE_DEV_CHANNEL").is_some();
        let product = if is_dev {
            "Gala Client (Dev)"
        } else {
            "Gala Client"
        };
        let exe_name = if is_dev {
            "Gala Client (Dev).exe"
        } else {
            "Gala Client.exe"
        };

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "STS Studio");
        res.set("ProductName", product);
        res.set("FileDescription", product);
        res.set("LegalCopyright", "© 2026 STS Studio");
        res.set("OriginalFilename", exe_name);
        res.set("InternalName", "oneclient_app");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
