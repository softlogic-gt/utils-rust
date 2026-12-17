# 0008. Forms load and save JSON, and the rules are stricter than PHP's

- Status: accepted
- Date: 2026-12-17

## Context

Vue compiles the server-rendered page, so a printed `{{ }}` would run as an interpolation. The app template neutralises printed values by inserting a zero-width space, which alters a value that is printed into a form field and submitted (carry-over note, ADR 0001 of the template). The PHP screens already load their data with `axios` from a `detail` route, but send a nested body (`user.name`, `modules[].modulepermissions[]`), and the controllers trust the caller: a user with the permission can open the god user, give anyone the god role, deactivate themselves, or rewrite any column of their own user through the profile.

## Decision

- The pages print only constants (`id`, `path`) as JSON props. Names, emails and descriptions travel as JSON in `detail` and in the save request, never in the HTML. Tests save a name with `{{ }}` and read it back unchanged.
- The bodies are flat (`name`, `email`, `active`, `role_ids`, `change_password`, `password`; `name`, `description`, `permissions`) so the validation errors have simple keys, and Spanish messages come from the typed input structs.
- Rules PHP did not have, which the phase asked for or which close an escalation:
  - a user holding the god role, and the god role itself, are `404` for everyone but god; nobody deletes the god role;
  - only god assigns the god role (`422` on `role_ids`);
  - you cannot deactivate or delete yourself, nor drop one of your own roles;
  - the profile saves only `name`, `email` and the password, and a new password needs the current one;
  - passwords follow the application's `password` rule (8 characters by default, instead of none for users and 6 for the profile);
  - a role with users cannot be deleted, and unknown permissions are rejected.

## Consequences

- The Vue components and the request bodies differ from PHP's, so an application that kept the PHP components cannot use these routes; `admin:publish` copies the new ones.
- A god user who removes all permissions from the god role locks the god user out of the screens, as in PHP; the god role is not special for routes (csgt-cancerbero).
- Someone with `catalogs.roles.update` can grant a role permissions they do not hold themselves. PHP allowed it too; limiting it needs a rule the product has not asked for.
