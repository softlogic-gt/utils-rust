# Parity with `csgt/utils` `v10.1.1`

One row per PHP feature. Status: `todo`, `done`, `changed` (done, deliberately different), `moved` (belongs to another package), or `dropped` (with the reason).

Fixtures in `parity/fixtures/` are recorded by `parity/run.sh` from PHP 8.3 with the `intl` extension and `app.locale = es`.

## Names

| PHP | Rust |
|---|---|
| `Utils::numberSpellout($n, $currency, $decimals, $sep, $sepWord)` | `spell_out(amount, &SpellOutOptions { currency, decimals, separator, separator_word })` |
| `$aCurrency` `'Q'`, `'GTQ'`, `'US$'` | `Currency::Q`, `Currency::Gtq`, `Currency::UsDollar` (`"Q".parse()`) |
| `Utils::fechaHumanoAMysql($date, $sep)` | `human_to_mysql_date(date, sep) -> Option<String>` |
| `Utils::fechaMysqlAHumano($date, $sep)` | `mysql_to_human_date(date, sep) -> Option<String>` |
| sentinels `'0000-00-00 00:00'`, `'00-00-0000 00:00'` | `None`; constants `HUMAN_TO_MYSQL_FAILURE`, `MYSQL_TO_HUMAN_FAILURE` |
| `Utils::tipoCambio()` | `exchange_rate().await -> f64`, feature `banguat` |

PHP defaults (`$aDecimals = 2`, `'.'`, `'con'`, `'/'`) are `SpellOutOptions::default()` and the caller passing `"/"`.

## Number spell-out

| PHP | Rust | Test | Status |
|---|---|---|---|
| Spanish integers 0 to 999 999 999 999 999 999 (ICU `es`, no ICU dependency) | `spell_out` | `integers_across_every_irregular_range`, `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | done |
| Negative amounts: `menos cinco`; `-0.5` loses its sign | `spell_out` | `what_php_cannot_format_is_an_error` (rows `-5`, `-1`, `-0.5`) | done |
| `uno` becomes `un` only when the whole integer part is `uno` | `spell_out` | `uno_loses_its_o_only_when_it_is_the_whole_integer_part` | done |
| Counts before `mil`/`millones`/`billones` take `un`/`veintiún`; `un millón`, `mil` | `spell` | `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | done |
| ICU soft hyphen (U+00AD) in `seis-`, `sete-`, `ocho-`, `nove-cientos` before a scale word | never emitted | `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds`, `output_never_contains_a_soft_hyphen` | changed, [ADR 0006](decisions/0006-strip-icu-soft-hyphen.md) |
| Currency word after the integer part, singular only when it equals 1 | `Currency`, `spell_out` | `currencies_are_singular_only_for_one` | done |
| Unknown currency: `ErrorException` | `UnknownCurrency` from `Currency::from_str` | `unknown_currency_code_is_rejected` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| Empty currency string means none | `currency: None` | `what_php_cannot_format_is_an_error` (row `["5", ""]`) | done |
| Decimals: leading zeros as `cero`, right-padded to `$decimals`, never truncated, `0` drops them | `spell_out` | `decimals_keep_leading_zeros_and_are_right_padded` | done |
| Custom separator and separator word; parts after the second are ignored | `SpellOutOptions` | `decimals_keep_leading_zeros_and_are_right_padded` | done |
| `"12."` is `doce con cero` | `spell_out` | `what_php_cannot_format_is_an_error` (row `12.`) | done |
| `TypeError` for `""`, `"abc"`, `".5"`, `"0x1A"` | `SpellOutError::InvalidAmount` | `what_php_cannot_format_is_an_error`, `amounts_that_are_not_digits_are_invalid` | done |
| Exponents, padded text and the wrong separator accepted through `float` | `InvalidAmount` | `what_php_cannot_format_is_an_error` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| 10^18 and above: digits or garbage | `SpellOutError::TooLarge` | `eighteen_digit_parts_are_too_large`, `counts_before_a_scale_word_take_un_and_unhyphenated_hundreds` | changed, [ADR 0002](decisions/0002-parse-amounts-strictly.md) |
| Empty separator: `ValueError` | `InvalidAmount` | `an_empty_separator_is_invalid` | done |
| Locale from `config('app.locale')` | Spanish only, hand-written | all | dropped: other locales are out of scope |

## Dates

| PHP | Rust | Test | Status |
|---|---|---|---|
| `d/m/Y` to `Y-m-d`, `d/m/Y H:i` to `Y-m-d H:i`; 1 or 2 digit day, month, hour; 1 to 4 digit year | `human_to_mysql_date` | `human_dates_become_mysql_dates` | done |
| Text with exactly one space is date and time; only its first 16 characters are read (seconds dropped) | `split_time` | `human_dates_become_mysql_dates`, `mysql_dates_become_human_dates` | done |
| Minutes need two digits; trailing text, extra spaces, other separators fail | `Input` | `field_widths_and_stray_characters`, `unparseable_human_dates_are_none` | done |
| Impossible dates and times roll over (31/02, 25/13, 24:00, 99:99, year 0, years past 9999) | `None` (`Moment::new`) | `human_dates_that_do_not_exist_are_none_where_carbon_rolls_over`, `leap_days_exist_only_in_leap_years` | changed, [ADR 0005](decisions/0005-reject-impossible-dates.md) |
| Custom separator, including empty | `separator` argument | `human_dates_become_mysql_dates`, `field_widths_and_stray_characters` | done |
| Failure returns `'0000-00-00 00:00'` | `None` | `unparseable_human_dates_are_none` | changed, [ADR 0003](decisions/0003-dates-return-option.md) |
| `Y-m-d` to `d/m/Y`, with time, custom output separator | `mysql_to_human_date` | `mysql_dates_become_human_dates` | done |
| `fechaMysqlAHumano` overflow (`0000-00-00` is `30/11/-0001`) | `None` | `mysql_dates_become_human_dates` | changed, [ADR 0005](decisions/0005-reject-impossible-dates.md) |
| Failure returns `'00-00-0000 00:00'` | `None` | `mysql_dates_become_human_dates` | changed, [ADR 0003](decisions/0003-dates-return-option.md) |
| Separator made of PHP format letters (`d`, `Y`, `\`) | literal text | none | changed, [ADR 0003](decisions/0003-dates-return-option.md) |

## Exchange rate

| PHP | Rust | Test | Status |
|---|---|---|---|
| `SoapClient` `TipoCambioDia`, returns `referencia` | `exchange_rate` | `returns_the_reference_rate_of_the_day` (recorded response), `posts_the_soap_envelope_php_would_send` | changed, [ADR 0004](decisions/0004-exchange-rate-over-https.md) |
| Any failure returns `0` (management contract) | returns `0.0` | `a_server_error_is_zero_not_an_error`, `a_soap_fault_is_zero`, `a_response_without_a_rate_is_zero`, `a_rate_that_is_not_a_number_is_zero`, `a_body_that_is_not_xml_is_zero`, `an_unreachable_service_is_zero` | done |
| `http://` endpoint | HTTPS endpoint, `ENDPOINT` | `the_default_endpoint_is_banguats_https_service` | changed, [ADR 0004](decisions/0004-exchange-rate-over-https.md) |

## Administration screens (feature `admin`)

The routes are `/catalogs/users`, `/catalogs/roles` (the nine routes of a CRUD without `show`) and `/profile`. Tests are in `tests/admin_users.rs`, `tests/admin_roles.rs`, `tests/admin_profile.rs` and `tests/admin_provider.rs`.

### Users

| PHP | Rust | Test | Status |
|---|---|---|---|
| Listing: name, email, created, active, through `CrudController` | `Crud<AdminUser>` | `the_listing_hides_god_users_from_everyone_but_god` | done |
| Listing leaves out the users that hold the god role unless the viewer is god | `users::crud` | `the_listing_hides_god_users_from_everyone_but_god` | done |
| Buttons from `Cancerbero::crudPermissions('catalogs.users')` | `crud_permissions` | `a_user_without_the_permission_gets_401_naming_it` | done |
| Routes guarded by the permission of the controller action | `Cancerbero::<U>::requires("catalogs.users.<action>")` on each route | `a_user_without_the_permission_gets_401_naming_it` | changed, [ADR 0007](decisions/0007-admin-screens-follow-the-users-table.md) |
| `detail`: `{user, roles, changePassword}`; roles ordered by name, god role only for god | `{user: {name, email, active, role_ids}, roles: [{id, name}]}` | `the_form_is_a_page_that_loads_its_data_as_json` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| `create` and `edit` render `catalogs-users-edit` with `id` and `path` | `admin-users-edit` with `id` and `path` as JSON props | `the_form_is_a_page_that_loads_its_data_as_json` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Name, email and roles required; Spanish messages | `StoreUser`, `UpdateUser` | `store_validates_in_spanish` | done |
| Email unique, ignoring the edited user | `unique(AdminUser::email, ignore = route("id"))` | `update_changes_the_password_only_when_asked` | done |
| Password required and confirmed on create or when `changePassword` is on; hashed | `StoreUser::password`, `UpdateUser::password` | `store_creates_the_user_with_a_hashed_password_and_its_roles`, `update_changes_the_password_only_when_asked` | done |
| The password has no length rule | the application's `password` rule (8 characters unless it registers a `PasswordRule`) | `store_validates_in_spanish` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Save in a transaction: user fields, then the roles are deleted and added again | `db::transaction`, `sync_roles` | `store_creates_the_user_with_a_hashed_password_and_its_roles` | done |
| `Cache::flush()` after saving | `csgt_cancerbero::invalidate_menus()`, which keeps the rest of the cache | `store_creates_the_user_with_a_hashed_password_and_its_roles` | changed, cancerbero ADR 0005 |
| A user holding the god role can be opened, saved and deleted by id by anyone with the permission | `404` for everyone but god (detail, edit, update, destroy) | `a_user_holding_the_god_role_does_not_exist_for_others` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| The god role is only hidden from the role list of non-god users | assigning it is a `422` on `role_ids` unless the caller is god | `the_god_role_is_assignable_only_by_god` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Nothing stops you from deactivating or demoting yourself | `422` on `active` or `role_ids` when you edit yourself that way | `nobody_deactivates_or_demotes_themselves` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Delete through `CrudController`, you included | `403` when you delete yourself; deleted user's roles go with it | `destroy_removes_the_user_but_never_yourself` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| A name such as `{{ 7*7 }}` | travels as JSON both ways and is never printed into the page | `a_name_with_vue_delimiters_round_trips_through_edit_and_update` | done |
| `show` route | not routed: `detail` returns the same data | none | dropped |

### Roles

| PHP | Rust | Test | Status |
|---|---|---|---|
| Listing: name, description, number of users; god role only for god | `Crud<Role>` | `the_god_role_is_invisible_to_others_and_can_never_be_deleted` | done |
| `detail`: the role, every module (ordered by name) with its module permissions, which ones the role holds, and the active users that have the role | `roles::detail` (three queries instead of one per module) | `the_detail_lists_every_module_permission_with_what_the_role_holds` | done |
| Save posts the whole `modules` tree | posts `permissions`, the names of the enabled ones | `store_creates_a_role_with_the_enabled_permissions_and_invalidates_menus` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Name and description required; Spanish messages | `SaveRole` | `store_validates_in_spanish_and_rejects_unknown_permissions` | done |
| A permission that does not exist is a database error | `422` on `permissions.<n>` | `store_validates_in_spanish_and_rejects_unknown_permissions` | changed |
| Update deletes the role's grants and writes the enabled ones, in a transaction | `save_permissions` | `update_replaces_the_permissions` | done |
| `Cache::flush()` after saving | `invalidate_menus()` | `update_replaces_the_permissions` | changed, cancerbero ADR 0005 |
| The god role can be opened, saved and deleted by id | `404` for everyone but god; nobody deletes it (`403`) | `the_god_role_is_invisible_to_others_and_can_never_be_deleted` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Deleting a role with users or grants is a foreign key error | `422` while it has users; its grants go with it | `destroy_deletes_an_unused_role_and_refuses_one_with_users` | changed |
| `RoleModule.vue` colours, select all, collapse | `RoleModule.vue` | none (Vue) | done |

### Profile

| PHP | Rust | Test | Status |
|---|---|---|---|
| `GET /profile` shows the Vue profile | `admin-profile` | `any_logged_in_user_sees_their_own_profile` | done |
| `detail` returns the whole user as JSON | `{name, email}` | `any_logged_in_user_sees_their_own_profile` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Name required, max 255; email required, valid, max 255, unique ignoring yourself | `UpdateProfile` | `name_and_email_are_validated_and_saved` | done |
| Password: `required|min:6`, confirmed, only when `changePassword` | the `password` rule, confirmed, only when `change_password` | `the_password_changes_only_with_the_current_one` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| Changing the password needs the current one | `current_password` | `the_password_changes_only_with_the_current_one` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| `$user->fill($request->user)` saves whatever the body names, the `id` included | saves `name`, `email` and the password of the logged-in user only | `only_the_logged_in_user_can_be_saved` | changed, [ADR 0008](decisions/0008-stricter-than-php-and-json-only-forms.md) |
| `/profile/0/detail` | `/profile/detail` | `any_logged_in_user_sees_their_own_profile` | changed |
| Any logged-in user, with no permission | the same: `Authenticate` only | `the_screens_are_for_logged_in_users_only` | done |
| Translations | none in the PHP package; texts are Spanish, as the views were | none | done |

## Out of this package

| PHP | Status |
|---|---|
| `Utils\Menu` (`menu`, `nodes`, `json`, `menuForRole`) | moved: `csgt-cancerbero`, feature `menu` (phase 3); `tree` is already in `csgt-menu` |
| `UsersController`, `RolesController`, `ProfileController`, their Vue views | feature `admin`, see [Administration screens](#administration-screens-feature-admin) |
| `GodMW` (`god` middleware alias) | dropped: a route that only god may open is a permission only the god role holds (`Acl::requires(..)`), and a handler asks `Cancerbero::<User>::is_god` |
| `InputField.vue` | dropped: no screen uses it |
| `make:csgtci`, `make:csgtdocker`, `make:csgtdocs`, `make:csgtutils` | moved to `app-template/` (phase 8), as files instead of generators: `.github/workflows/ci.yml`, `Dockerfile` and `compose.yaml`, `README.md` and `AGENTS.md`, and the wired app itself ([ADR 0002](../app-template/docs/decisions/0002-wire-the-csgt-packages.md), [ADR 0003](../app-template/docs/decisions/0003-docker-image.md)) |
| `UtilsServiceProvider`, `Utils` facade and alias | dropped: a plain crate needs no provider; the functions are free functions |
