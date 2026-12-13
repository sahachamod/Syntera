extern crate proc_macro;

use darling::FromMeta;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, ItemFn};

#[derive(Debug, FromMeta)]
#[allow(dead_code)]
struct ControllerArgs {
    #[darling(default)]
    path: Option<String>,
    #[darling(default)]
    middleware: Option<String>,
}

#[derive(Debug, FromMeta)]
struct ModelArgs {
    #[darling(default)]
    table: Option<String>,
    #[darling(default)]
    primary_key: Option<String>,
    #[darling(default)]
    timestamps: Option<bool>,
    #[darling(default)]
    soft_deletes: Option<bool>,
}

#[derive(Debug, FromMeta)]
struct GuardArgs {
    #[darling(default)]
    role: Option<String>,
    #[darling(default)]
    permission: Option<String>,
}

fn parse_attr_args(args: TokenStream) -> syn::Result<Vec<syn::Meta>> {
    struct AttrArgs(Vec<syn::Meta>);
    impl syn::parse::Parse for AttrArgs {
        fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
            let mut metas = Vec::new();
            while !input.is_empty() {
                metas.push(input.parse()?);
                if !input.is_empty() {
                    input.parse::<syn::Token![,]>()?;
                }
            }
            Ok(AttrArgs(metas))
        }
    }
    let parsed = syn::parse::<AttrArgs>(args)?;
    Ok(parsed.0)
}

fn nested_meta_from_meta(metas: &[syn::Meta]) -> Vec<darling::ast::NestedMeta> {
    metas
        .iter()
        .map(|m| darling::ast::NestedMeta::Meta(m.clone()))
        .collect()
}

#[proc_macro_attribute]
pub fn controller(args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let input = parse_macro_input!(input as DeriveInput);

    let args = match ControllerArgs::from_list(&nested) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let name = &input.ident;
    let path = args
        .path
        .unwrap_or_else(|| format!("/{}", to_snake_case(&name.to_string())));

    let expanded = quote! {
        #input

        impl #name {
            pub fn route_prefix() -> &'static str {
                #path
            }
        }
    };

    TokenStream::from(expanded)
}

/// Named-field identifiers of a struct, skipping the columns `Model`/`SoftDelete`
/// already manage themselves (`id`, `created_at`, `updated_at`, `deleted_at`).
fn fillable_field_names(input: &DeriveInput) -> Vec<String> {
    const MANAGED: &[&str] = &["id", "created_at", "updated_at", "deleted_at"];
    match &input.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(fields) => fields
                .named
                .iter()
                .filter_map(|f| f.ident.as_ref().map(|i| i.to_string()))
                .filter(|name| !MANAGED.contains(&name.as_str()))
                .collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// Whether the struct's primary-key field is a `Uuid` (or `Option<Uuid>`).
fn primary_key_is_uuid(input: &DeriveInput, pk: &str) -> bool {
    let fields = match &input.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(fields) => &fields.named,
            _ => return false,
        },
        _ => return false,
    };
    fields
        .iter()
        .find(|f| f.ident.as_ref().map(|i| i == pk).unwrap_or(false))
        .map(|f| is_uuid_type(&f.ty))
        .unwrap_or(false)
}

fn is_uuid_type(ty: &syn::Type) -> bool {
    let syn::Type::Path(path) = ty else {
        return false;
    };
    let Some(last) = path.path.segments.last() else {
        return false;
    };
    if last.ident == "Uuid" {
        return true;
    }
    if last.ident == "Option" {
        if let syn::PathArguments::AngleBracketed(args) = &last.arguments {
            if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                return is_uuid_type(inner);
            }
        }
    }
    false
}

/// Implements `syntara_orm::Model` (and, with `soft_deletes = true`,
/// `syntara_orm::SoftDelete`) for a struct, so it doesn't need to be written
/// by hand the way `syntara generate model` writes it. The struct must
/// `#[derive(serde::Serialize, serde::Deserialize)]` itself (not added here,
/// so it composes with other derives); `from_json`/`to_json` go through
/// serde, so every field needs to round-trip through it.
///
/// A `Uuid` (or `Option<Uuid>`) primary key is detected and reported through
/// `Model::uuid_primary_key`, so `create` generates the key when it is
/// missing and lookups bind it as a UUID rather than as text (which
/// PostgreSQL rejects for `uuid` columns).
#[proc_macro_attribute]
pub fn model(args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let input = parse_macro_input!(input as DeriveInput);

    let args = match ModelArgs::from_list(&nested) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let name = &input.ident;
    let table = args
        .table
        .unwrap_or_else(|| pluralize(&to_snake_case(&name.to_string())));
    let pk = args.primary_key.unwrap_or_else(|| "id".to_string());
    let timestamps = args.timestamps.unwrap_or(true);
    let soft_deletes = args.soft_deletes.unwrap_or(false);
    let fillable = fillable_field_names(&input);
    let uuid_primary_key = primary_key_is_uuid(&input, &pk).then(|| {
        quote! {
            fn uuid_primary_key() -> bool {
                true
            }
        }
    });

    let soft_delete_impl = soft_deletes.then(|| {
        quote! {
            impl syntara_core::prelude::SoftDelete for #name {}
        }
    });

    let expanded = quote! {
        #input

        impl syntara_core::prelude::Model for #name {
            fn table_name() -> &'static str {
                #table
            }

            fn primary_key() -> &'static str {
                #pk
            }

            fn fillable() -> &'static [&'static str] {
                &[#(#fillable),*]
            }

            fn timestamps() -> bool {
                #timestamps
            }

            #uuid_primary_key

            fn from_json(data: serde_json::Value) -> syntara_core::prelude::OrmResult<Self> {
                serde_json::from_value(data)
                    .map_err(|e| syntara_core::prelude::OrmError::SerializationError(e.to_string()))
            }

            fn to_json(&self) -> syntara_core::prelude::OrmResult<serde_json::Value> {
                serde_json::to_value(self)
                    .map_err(|e| syntara_core::prelude::OrmError::SerializationError(e.to_string()))
            }
        }

        #soft_delete_impl
    };

    TokenStream::from(expanded)
}

/// Generates a real axum middleware function — `async fn NAME(request:
/// Request<Body>, next: Next) -> Result<Response, SyntaraError>` — that
/// checks the authenticated user (set in request extensions by an earlier
/// `syntara_core::auth::guard::auth_guard` layer) against the given role or
/// permission, via the real `RoleGuard`/`PermissionGuard`. Replaces the
/// annotated item entirely — it only needs to supply the function name;
/// give it an empty body (`#[guard(role = "admin")] async fn admin_only()
/// {}`) and wire it in with
/// `.route_layer(axum::middleware::from_fn(admin_only))`.
#[proc_macro_attribute]
pub fn guard(args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let input = parse_macro_input!(input as ItemFn);

    let args = match GuardArgs::from_list(&nested) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let fn_name = &input.sig.ident;
    let fn_vis = &input.vis;

    let check = match (&args.role, &args.permission) {
        (Some(role), None) => quote! {
            syntara_core::auth::guard::RoleGuard::any(vec![#role.to_string()])
                .check(request, next)
                .await
        },
        (None, Some(perm)) => quote! {
            syntara_core::auth::guard::PermissionGuard::any(vec![#perm.to_string()])
                .check(request, next)
                .await
        },
        (Some(_), Some(_)) => {
            return TokenStream::from(
                syn::Error::new_spanned(fn_name, "#[guard] takes `role` or `permission`, not both")
                    .to_compile_error(),
            )
        }
        (None, None) => {
            return TokenStream::from(
                syn::Error::new_spanned(
                    fn_name,
                    "#[guard] needs `role = \"...\"` or `permission = \"...\"`",
                )
                .to_compile_error(),
            )
        }
    };

    let expanded = quote! {
        #fn_vis async fn #fn_name(
            request: axum::http::Request<axum::body::Body>,
            next: axum::middleware::Next,
        ) -> Result<axum::response::Response, syntara_core::error::SyntaraError> {
            #check
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(Dto, attributes(validate))]
pub fn derive_dto(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let expanded = quote! {
        impl #name {
            pub fn from_json(value: serde_json::Value) -> Result<Self, serde_json::Error> {
                serde_json::from_value(value)
            }

            pub fn to_json(&self) -> serde_json::Value {
                serde_json::to_value(self).unwrap_or_default()
            }
        }
    };

    TokenStream::from(expanded)
}

/// Implements `syntara_core::events::Event`. The struct must itself
/// `#[derive(serde::Serialize)]`, since `payload()` goes through it.
#[proc_macro_derive(Event, attributes(event))]
pub fn derive_event(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let event_name = to_snake_case(&name.to_string());

    let expanded = quote! {
        impl syntara_core::events::Event for #name {
            fn name(&self) -> &str {
                #event_name
            }

            fn payload(&self) -> serde_json::Value {
                serde_json::to_value(self).unwrap_or_default()
            }
        }
    };

    TokenStream::from(expanded)
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.push(c.to_lowercase().next().unwrap());
        } else {
            result.push(c);
        }
    }
    result
}

fn pluralize(s: &str) -> String {
    if s.ends_with("ss")
        || s.ends_with("sh")
        || s.ends_with("ch")
        || s.ends_with('x')
        || s.ends_with('z')
    {
        format!("{s}es")
    } else if s.ends_with('s') {
        // Already looks plural ("Posts" -> "posts") — leave it alone rather
        // than risk "postses".
        s.to_string()
    } else if s.ends_with('y')
        && !s.ends_with("ay")
        && !s.ends_with("ey")
        && !s.ends_with("oy")
        && !s.ends_with("uy")
    {
        format!("{}ies", &s[..s.len() - 1])
    } else {
        format!("{s}s")
    }
}
