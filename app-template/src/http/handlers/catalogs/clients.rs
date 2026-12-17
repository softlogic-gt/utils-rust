use csgt_crud::{Crud, Field, Rule};

use crate::models::Client;

/// The declaration of the screen. It runs on every request, so it may read the database.
fn crud() -> Crud<Client> {
    Crud::new()
        .title("Clientes")
        .field(
            Field::text("name")
                .label("Nombre")
                .rules([Rule::Required, Rule::Max(100.0)]),
        )
        .field(Field::text("email").label("Email").rules([Rule::Nullable, Rule::Email]))
        .field(Field::boolean("active").label("Activo"))
}

csgt_crud::handlers!(crud);
