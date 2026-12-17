# 0007. The admin screens follow the `users` table, not the application's user type

- Status: accepted
- Date: 2026-12-17

## Context

`UsersController`, `RolesController` and `ProfileController` use `App\Models\User`. A crate cannot name the application's `User`, and `csgt_crud::Crud<M>` needs a model with its table and columns. The permission middleware names the permission of a route from the handler's path, and the handlers of this crate are generic, so their paths are `csgt_utils::admin::users::index<..>`, not `app::http::handlers::catalogs::users::index`.

## Decision

- The crate defines `AdminUser`, a model over `users` with `id`, `name`, `email`, `active`, `password` and the timestamps. Every other column of the table keeps its default, so the application only needs the columns csgt-auth and csgt-cancerbero already require. `password` is `#[serde(skip)]`.
- The handlers are generic over the application's user type `U` only to ask csgt-cancerbero who is logged in (`Cancerbero::<U>`). `routes::<U>` mounts them.
- `routes` declares the permission of every route with `Cancerbero::<U>::requires("catalogs.users.edit")` and so on, which are the names the existing `module_permissions` rows have. It puts `Authenticate` around them, so mounting them in a route group without access control does not open them.
- The listing buttons come from `Cancerbero::<U>::crud_permissions` on every request, passed to `Crud::permissions`. The screens do not depend on the `crud` feature of csgt-cancerbero (the `csgt_crud::Permissions` binding): that binding serves the application's own CRUDs.

## Consequences

- The module names and URLs (`catalogs.users`, `catalogs.roles`) are fixed, as they are in PHP. An application that wants other URLs does not use `routes`.
- Adding a column to `users` that has no default breaks `create!(AdminUser { .. })`; the application gives it a default.
- The roles listing uses csgt-cancerbero's `Role` model, so a change of its columns reaches this crate.
