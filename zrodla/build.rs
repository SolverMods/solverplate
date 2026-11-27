//! Ikona i opis pliku wykonywalnego w systemie Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/ikona.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut zasoby = winresource::WindowsResource::new();
        zasoby.set_icon("assets/ikona.ico");
        zasoby.set("ProductName", "Generator tablic rejestracyjnych");
        zasoby.set("FileDescription", "Generator polskich tablic rejestracyjnych");
        zasoby.set("LegalCopyright", "Krój i układ znaków wg Dz.U. 2024 poz. 1709");
        if let Err(e) = zasoby.compile() {
            // brak kompilatora zasobów nie może zatrzymać budowania - program działa i bez ikony pliku
            println!("cargo:warning=nie osadzono ikony pliku exe: {e}");
        }
    }
}
