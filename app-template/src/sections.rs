//! The modules of the app (`Sections.php` in PHP): what the seeders write and what the menu shows.

use csgt_cancerbero::{Permissions, Section};

pub const SECTIONS: &[Section] = &[
    Section::new("Inicio", "Inicio", "index", 1000)
        .icon("fa fa-home")
        .permissions(Permissions::Index),
    // A header: groups the sections below it in the menu.
    Section::new("Catálogos", "", "catalogs", 2000)
        .icon("fa fa-book")
        .permissions(Permissions::None),
    Section::new("Clientes", "Catálogos - Clientes", "catalogs.clients", 100)
        .icon("fa fa-address-book")
        .parent("catalogs"),
    Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 200)
        .icon("fa fa-users")
        .parent("catalogs"),
    Section::new("Roles", "Catálogos - Roles", "catalogs.roles", 300)
        .icon("fa fa-key")
        .parent("catalogs"),
];
