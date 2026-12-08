#![forbid(unsafe_code)]
//! SigmaOS-flatpak-portals — xdg-desktop-portal inventory.
//!
//! Parses .portal files ([portal] DBusName/Interfaces/UseIn),
//! portal.conf backend selection, and running portal processes.

use std::collections::BTreeMap;
use std::path::Path;

/// A registered portal backend.
#[derive(Debug, Clone, PartialEq)]
pub struct Portal {
    pub file: String,
    pub dbus_name: String,
    pub interfaces: Vec<String>,
    pub use_in: Vec<String>,
}

/// Parse a .portal INI file.
pub fn parse_portal(text: &str) -> Option<Portal> {
    let mut dbus = String::new();
    let mut ifaces = Vec::new();
    let mut use_in = Vec::new();
    let mut in_portal = false;
    for raw in text.lines() {
        let l = raw.trim();
        if l.starts_with('[') {
            in_portal = l == "[portal]";
            continue;
        }
        if !in_portal {
            continue;
        }
        if let Some(v) = l.strip_prefix("DBusName=") {
            dbus = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Interfaces=") {
            ifaces = v
                .split(';')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else if let Some(v) = l.strip_prefix("UseIn=") {
            use_in = v
                .split(';')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    if dbus.is_empty() {
        None
    } else {
        Some(Portal {
            file: String::new(),
            dbus_name: dbus,
            interfaces: ifaces,
            use_in,
        })
    }
}

/// Scan a portals dir.
pub fn scan_portals(dir: &Path) -> Vec<Portal> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().map(|x| x == "portal").unwrap_or(false) {
            if let Ok(t) = std::fs::read_to_string(&p) {
                if let Some(mut portal) = parse_portal(&t) {
                    portal.file = e.file_name().to_string_lossy().to_string();
                    out.push(portal);
                }
            }
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file));
    out
}

/// interface-prefix → backend mapping rows.
pub type BackendMap = Vec<(String, String)>;

/// Parse portal.conf: [preferred] / [fallback] backend ordering.
pub fn parse_portal_conf(text: &str) -> (BackendMap, BackendMap) {
    // returns (preferred, fallback) as (interface_prefix, backend) pairs
    let mut pref = Vec::new();
    let mut fb = Vec::new();
    let mut section = String::new();
    for raw in text.lines() {
        let l = raw.trim();
        if l.starts_with('[') {
            section = l.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let pair = (k.trim().to_string(), v.trim().to_string());
            match section.as_str() {
                "preferred" => pref.push(pair),
                "fallback" => fb.push(pair),
                _ => {}
            }
        }
    }
    (pref, fb)
}

/// Interfaces a portal claims, indexed by portal file.
pub fn interface_map(portals: &[Portal]) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for p in portals {
        for i in &p.interfaces {
            m.entry(i.clone()).or_default().push(p.file.clone());
        }
    }
    m
}

/// Portals usable under a given desktop (UseIn contains it or is empty).
pub fn usable_for<'a>(portals: &'a [Portal], desktop: &str) -> Vec<&'a Portal> {
    portals
        .iter()
        .filter(|p| p.use_in.is_empty() || p.use_in.iter().any(|u| u.eq_ignore_ascii_case(desktop)))
        .collect()
}

/// Live inventory across standard dirs.
pub fn live_portals() -> Vec<Portal> {
    let mut out = Vec::new();
    for d in [
        "/usr/share/xdg-desktop-portal/portals",
        "/usr/local/share/xdg-desktop-portal/portals",
        "/etc/xdg-desktop-portal/portals",
    ] {
        out.extend(scan_portals(Path::new(d)));
    }
    // dedup by file name
    out.sort_by(|a, b| a.file.cmp(&b.file));
    out.dedup_by(|a, b| a.file == b.file);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let t = "[portal]\nDBusName=org.freedesktop.impl.portal.desktop.gtk\nInterfaces=org.freedesktop.impl.portal.FileChooser;org.freedesktop.impl.portal.Print;\nUseIn=gnome;\n";
        let p = parse_portal(t).unwrap();
        assert_eq!(p.dbus_name, "org.freedesktop.impl.portal.desktop.gtk");
        assert_eq!(p.interfaces.len(), 2);
        assert_eq!(p.use_in, vec!["gnome"]);
    }

    #[test]
    fn conf_parse() {
        let (pref, fb) = parse_portal_conf("[preferred]\norg.freedesktop.impl.portal.FileChooser=gtk\n[fallback]\norg.freedesktop.impl.portal.*=gtk\n");
        assert_eq!(pref[0].1, "gtk");
        assert_eq!(fb[0].1, "gtk");
    }

    #[test]
    fn usable_filter() {
        let ps = vec![
            Portal {
                file: "a".into(),
                dbus_name: "d".into(),
                interfaces: vec![],
                use_in: vec!["gnome".into()],
            },
            Portal {
                file: "b".into(),
                dbus_name: "d".into(),
                interfaces: vec![],
                use_in: vec![],
            },
        ];
        assert_eq!(usable_for(&ps, "gnome").len(), 2);
        assert_eq!(usable_for(&ps, "kde").len(), 1);
    }
}
