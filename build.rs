//! Gives the Windows standalone program its icon (assets/icon.ico, the person's artwork).

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon-module.ico");
    println!("cargo:rerun-if-changed=assets/icon-bank.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        // icon id 2: module files (.ritmom), the program's icon with a sound-module badge
        res.set_icon_with_id("assets/icon-module.ico", "2");
        // icon id 3: bank files (.ritmoj), the program's icon with a bank badge (pads, "BANK")
        res.set_icon_with_id("assets/icon-bank.ico", "3");
        res.set("ProductName", "Ritmo-6");
        res.set("CompanyName", "Geranium");
        res.set("FileDescription", "Ritmo-6 rhythm synth");
        if let Err(e) = res.compile() {
            println!("cargo:warning=no program icon: {e}");
        }
    }
}