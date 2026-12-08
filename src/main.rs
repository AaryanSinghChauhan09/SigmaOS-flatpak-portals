#![forbid(unsafe_code)]
use flatpak_portals::*;

fn main() {
    let portals = live_portals();
    println!("portals: {}", portals.len());
    for p in &portals {
        println!(
            "  {} [{} ifaces] use_in={:?}",
            p.file,
            p.interfaces.len(),
            p.use_in
        );
    }
    let imap = interface_map(&portals);
    println!("unique interfaces: {}", imap.len());
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into());
    let usable = usable_for(&portals, &desktop);
    println!("usable on '{desktop}': {}", usable.len());
    for c in [
        "/usr/share/xdg-desktop-portal/portals/portals.conf",
        "/etc/xdg-desktop-portal/portals.conf",
        "/usr/share/xdg-desktop-portal/portals.conf",
    ] {
        if let Ok(t) = std::fs::read_to_string(c) {
            let (pref, fb) = parse_portal_conf(&t);
            println!(
                "portal.conf {c}: preferred={} fallback={}",
                pref.len(),
                fb.len()
            );
            for (k, v) in pref.iter().take(8) {
                println!("  {k} -> {v}");
            }
        }
    }
}
