// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use flatpak_portals::{parse_portal, usable_for};

#[test]
fn parse_portal_and_filter_for_desktop() {
    // Arrange
    let text = "[portal]\nDBusName=org.freedesktop.impl.portal.desktop.gtk\nInterfaces=org.freedesktop.impl.portal.FileChooser;\nUseIn=xfce;cinnamon;\n";

    // Act
    let portal = parse_portal(text).expect("parse portal");
    let xfce = usable_for(std::slice::from_ref(&portal), "xfce");
    let kde = usable_for(std::slice::from_ref(&portal), "kde");

    // Assert
    assert_eq!(xfce.len(), 1);
    assert!(kde.is_empty());
}
