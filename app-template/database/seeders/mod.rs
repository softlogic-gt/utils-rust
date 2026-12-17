use laravel::db::seeder;

use crate::sections::SECTIONS;

/// Modules, permissions and menus, then the god user. The order matters: the god user is granted the module
/// permissions that exist when it is seeded. It needs `CSGT_GOD_PASSWORD` (`laravel csgt:god --init` writes it).
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    csgt_cancerbero::seed::all(SECTIONS).await?;

    csgt_cancerbero::seed::god_user().await
}
