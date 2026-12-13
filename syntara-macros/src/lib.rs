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

/// Options for `#[derive(Model)]` (from `#[syntara(...)]` on the struct) and
/// `#[model(...)]`.
#[derive(Debug, Default, FromMeta)]
struct ModelArgs {
    #[darling(default)]
    table: Option<String>,
    #[darling(default)]
    primary_key: Option<String>,
    #[darling(default)]
    timestamps: Option<bool>,
    #[darling(default)]
    soft_deletes: Option<bool>,
    /// Comma-separated column list; overrides the default fillable set.
    #[darling(default)]
    fillable: Option<String>,
    /// Comma-separated column list, added to fields marked `#[syntara(hidden)]`.
    #[darling(default)]
    hidden: Option<String>,
}

#[derive(Debug, FromMeta)]
#[allow(dead_code)]
struct RouteArgs {
    path: String,
    #[darling(default)]
    method: Option<String>,
}

#[derive(Debug, FromMeta)]
struct MiddlewareArgs {
    #[darling(default)]
    priority: Option<i32>,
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

/// Implements `syntara_orm::Model` for a struct, like `#[derive(Model)]`, and
/// adds whichever of `Debug`, `Clone`, `Serialize` and `Deserialize` the
/// struct does not already derive.
///
/// ```ignore
/// #[model(table = "users")]
/// pub struct User {
///     #[syntara(primary_key)]
///     pub id: uuid::Uuid,
///     pub email: String,
///     #[syntara(hidden)]
///     pub password_hash: String,
/// }
/// ```
///
/// Takes the same options as `#[derive(Model)]`.
///
/// Put `#[model]` above any `#[derive(...)]` on the struct: an attribute
/// macro only sees the attributes that follow it, so a `Serialize` derived
/// above it would be derived a second time.
#[proc_macro_attribute]
pub fn model(args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let mut input = parse_macro_input!(input as DeriveInput);

    let args = match ModelArgs::from_list(&nested) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let model_impl = match model_impl(&input, args) {
        Ok(tokens) => tokens,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };

    // An attribute macro can't declare helper attributes, so the field-level
    // `#[syntara(...)]` markers (already read above) must not be re-emitted.
    if let syn::Data::Struct(data) = &mut input.data {
        for field in data.fields.iter_mut() {
            field.attrs.retain(|a| !a.path().is_ident("syntara"));
        }
    }
    input.attrs.retain(|a| !a.path().is_ident("syntara"));

    let derived = derived_trait_names(&input.attrs);
    let mut derives = Vec::new();
    if !derived.iter().any(|d| d == "Debug") {
        derives.push(quote!(::core::fmt::Debug));
    }
    if !derived.iter().any(|d| d == "Clone") {
        derives.push(quote!(::core::clone::Clone));
    }
    let mut needs_serde_crate = false;
    if !derived.iter().any(|d| d == "Serialize") {
        derives.push(quote!(::syntara_orm::__private::serde::Serialize));
        needs_serde_crate = true;
    }
    if !derived.iter().any(|d| d == "Deserialize") {
        derives.push(quote!(::syntara_orm::__private::serde::Deserialize));
        needs_serde_crate = true;
    }
    let derive_attr = if derives.is_empty() {
        quote!()
    } else {
        quote!(#[derive(#(#derives),*)])
    };
    // Lets the serde derives work without a direct `serde` dependency.
    let serde_crate_attr = if needs_serde_crate {
        quote!(#[serde(crate = "::syntara_orm::__private::serde")])
    } else {
        quote!()
    };

    let expanded = quote! {
        #derive_attr
        #serde_crate_attr
        #input

        #model_impl
    };

    TokenStream::from(expanded)
}

/// Implements `syntara_orm::Model` (and `SoftDelete` when the table has a
/// `deleted_at` column) from the struct's fields. The struct must also derive
/// `serde::Serialize` and `serde::Deserialize`; field names are the column
/// names.
///
/// ```ignore
/// use syntara_orm::prelude::*;
///
/// #[derive(Debug, Clone, Serialize, Deserialize, Model)]
/// #[syntara(table = "posts")]
/// pub struct Post {
///     #[syntara(primary_key)]
///     pub id: Uuid,
///     pub title: String,
///     pub created_at: DateTime<Utc>,
///     pub updated_at: DateTime<Utc>,
/// }
/// ```
///
/// Struct options, in `#[syntara(...)]`:
/// - `table = "..."`: table name (default: the struct name, snake_case and pluralized)
/// - `primary_key = "..."`: key column (default: the field marked `#[syntara(primary_key)]`, else `id`)
/// - `timestamps = bool`: whether `create`/`update_record` write `created_at`/`updated_at`
///   (default: true when the struct has both fields)
/// - `soft_deletes = bool`: implement `SoftDelete` (default: true when the struct has `deleted_at`)
/// - `fillable = "a, b"`: mass-assignable columns (default: every field except the
///   primary key, the timestamp columns and fields marked `#[syntara(guarded)]`)
/// - `hidden = "a, b"`: columns removed by `to_filtered_json`, in addition to fields
///   marked `#[syntara(hidden)]`
///
/// Field markers: `#[syntara(primary_key)]`, `#[syntara(hidden)]`, `#[syntara(guarded)]`.
///
/// A `uuid::Uuid` primary key sets `Model::uuid_primary_key`, so `create`
/// generates the key and string ids are bound as UUIDs.
#[proc_macro_derive(Model, attributes(syntara))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let result = struct_model_args(&input).and_then(|args| model_impl(&input, args));
    match result {
        Ok(tokens) => TokenStream::from(tokens),
        Err(e) => TokenStream::from(e.to_compile_error()),
    }
}

/// Reads every `#[syntara(...)]` attribute on the struct itself.
fn struct_model_args(input: &DeriveInput) -> syn::Result<ModelArgs> {
    let mut nested = Vec::new();
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("syntara")) {
        let list = attr.meta.require_list()?;
        nested.extend(
            darling::ast::NestedMeta::parse_meta_list(list.tokens.clone())
                .map_err(|e| syn::Error::new_spanned(attr, e))?,
        );
    }
    ModelArgs::from_list(&nested).map_err(|e| syn::Error::new_spanned(&input.ident, e.to_string()))
}

#[derive(Default)]
struct FieldMarkers {
    primary_key: bool,
    hidden: bool,
    guarded: bool,
}

fn field_markers(field: &syn::Field) -> syn::Result<FieldMarkers> {
    let mut markers = FieldMarkers::default();
    for attr in field.attrs.iter().filter(|a| a.path().is_ident("syntara")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("primary_key") {
                markers.primary_key = true;
            } else if meta.path.is_ident("hidden") {
                markers.hidden = true;
            } else if meta.path.is_ident("guarded") {
                markers.guarded = true;
            } else {
                return Err(meta
                    .error("unknown field option; expected `primary_key`, `hidden` or `guarded`"));
            }
            Ok(())
        })?;
    }
    Ok(markers)
}

/// Whether `ty` is `Uuid` / `uuid::Uuid` (or an `Option` of it).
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

fn split_list(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Generates `impl syntara_orm::Model` (plus `SoftDelete` if enabled).
fn model_impl(input: &DeriveInput, args: ModelArgs) -> syn::Result<proc_macro2::TokenStream> {
    let syn::Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Model can only be implemented for structs",
        ));
    };
    let syn::Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Model requires a struct with named fields (they are the column names)",
        ));
    };

    let mut columns = Vec::new();
    let mut marked_pk: Option<(String, &syn::Type)> = None;
    let mut hidden: Vec<String> = args.hidden.as_deref().map(split_list).unwrap_or_default();
    let mut guarded = Vec::new();
    for field in &fields.named {
        let column = field.ident.as_ref().expect("named field").to_string();
        let column = column.strip_prefix("r#").unwrap_or(&column).to_string();
        let markers = field_markers(field)?;
        if markers.primary_key {
            if marked_pk.is_some() {
                return Err(syn::Error::new_spanned(
                    field,
                    "only one field can be marked #[syntara(primary_key)]",
                ));
            }
            marked_pk = Some((column.clone(), &field.ty));
        }
        if markers.hidden && !hidden.contains(&column) {
            hidden.push(column.clone());
        }
        if markers.guarded {
            guarded.push(column.clone());
        }
        columns.push((column, &field.ty));
    }

    let pk = match (&marked_pk, &args.primary_key) {
        (Some((marked, _)), Some(named)) if marked != named => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                format!(
                    "primary_key = \"{named}\" conflicts with the field `{marked}` marked #[syntara(primary_key)]"
                ),
            ));
        }
        (Some((marked, _)), _) => marked.clone(),
        (None, Some(named)) => named.clone(),
        (None, None) => "id".to_string(),
    };
    let uuid_pk = columns
        .iter()
        .find(|(c, _)| *c == pk)
        .is_some_and(|(_, ty)| is_uuid_type(ty));

    let has = |name: &str| columns.iter().any(|(c, _)| c == name);
    let timestamps = args
        .timestamps
        .unwrap_or_else(|| has("created_at") && has("updated_at"));
    let soft_deletes = args.soft_deletes.unwrap_or_else(|| has("deleted_at"));

    let fillable: Vec<String> = match &args.fillable {
        Some(list) => split_list(list),
        None => columns
            .iter()
            .map(|(c, _)| c.clone())
            .filter(|c| {
                *c != pk
                    && !matches!(c.as_str(), "created_at" | "updated_at" | "deleted_at")
                    && !guarded.contains(c)
            })
            .collect(),
    };

    let name = &input.ident;
    let table = args
        .table
        .unwrap_or_else(|| pluralize(&to_snake_case(&name.to_string())));
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let soft_delete_impl = if soft_deletes {
        quote! {
            impl #impl_generics ::syntara_orm::SoftDelete for #name #ty_generics #where_clause {}
        }
    } else {
        quote!()
    };

    Ok(quote! {
        impl #impl_generics ::syntara_orm::Model for #name #ty_generics #where_clause {
            fn table_name() -> &'static str {
                #table
            }

            fn primary_key() -> &'static str {
                #pk
            }

            fn uuid_primary_key() -> bool {
                #uuid_pk
            }

            fn fillable() -> &'static [&'static str] {
                &[#(#fillable),*]
            }

            fn hidden() -> &'static [&'static str] {
                &[#(#hidden),*]
            }

            fn timestamps() -> bool {
                #timestamps
            }

            fn from_json(
                data: ::syntara_orm::__private::serde_json::Value,
            ) -> ::syntara_orm::OrmResult<Self> {
                ::core::result::Result::Ok(::syntara_orm::__private::serde_json::from_value(data)?)
            }

            fn to_json(
                &self,
            ) -> ::syntara_orm::OrmResult<::syntara_orm::__private::serde_json::Value> {
                ::core::result::Result::Ok(::syntara_orm::__private::serde_json::to_value(self)?)
            }
        }

        #soft_delete_impl
    })
}

/// The last path segment of every trait in the item's `#[derive(...)]` lists.
fn derived_trait_names(attrs: &[syn::Attribute]) -> Vec<String> {
    let mut names = Vec::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        let _ = attr.parse_nested_meta(|meta| {
            if let Some(last) = meta.path.segments.last() {
                names.push(last.ident.to_string());
            }
            Ok(())
        });
    }
    names
}

#[proc_macro_attribute]
pub fn get(args: TokenStream, input: TokenStream) -> TokenStream {
    route_macro("GET", args, input)
}

#[proc_macro_attribute]
pub fn post(args: TokenStream, input: TokenStream) -> TokenStream {
    route_macro("POST", args, input)
}

#[proc_macro_attribute]
pub fn put(args: TokenStream, input: TokenStream) -> TokenStream {
    route_macro("PUT", args, input)
}

#[proc_macro_attribute]
pub fn patch(args: TokenStream, input: TokenStream) -> TokenStream {
    route_macro("PATCH", args, input)
}

#[proc_macro_attribute]
pub fn delete(args: TokenStream, input: TokenStream) -> TokenStream {
    route_macro("DELETE", args, input)
}

fn route_macro(method: &str, args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let input = parse_macro_input!(input as ItemFn);

    let path = match RouteArgs::from_list(&nested) {
        Ok(v) => v.path,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let fn_name = &input.sig.ident;
    let fn_vis = &input.vis;
    let fn_block = &input.block;
    let fn_inputs = &input.sig.inputs;
    let fn_output = &input.sig.output;
    let fn_asyncness = &input.sig.asyncness;

    let expanded = quote! {
        #fn_vis #fn_asyncness fn #fn_name(#fn_inputs) #fn_output #fn_block
    };

    let _ = method;
    let _ = path;

    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn middleware(args: TokenStream, input: TokenStream) -> TokenStream {
    let metas = match parse_attr_args(args) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    let nested = nested_meta_from_meta(&metas);
    let input = parse_macro_input!(input as DeriveInput);

    let args = match MiddlewareArgs::from_list(&nested) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let name = &input.ident;
    let priority = args.priority.unwrap_or(100);

    let expanded = quote! {
        #input

        impl #name {
            pub fn priority() -> i32 {
                #priority
            }
        }
    };

    TokenStream::from(expanded)
}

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
    let fn_block = &input.block;
    let fn_inputs = &input.sig.inputs;
    let fn_output = &input.sig.output;
    let fn_asyncness = &input.sig.asyncness;

    let role_check = if let Some(role) = &args.role {
        quote! {
            if !user.has_role(#role) {
                return Err(syntara_core::error::SyntaraError::Forbidden(
                    format!("Required role: {}", #role)
                ));
            }
        }
    } else {
        quote! {}
    };

    let permission_check = if let Some(perm) = &args.permission {
        quote! {
            if !user.has_permission(#perm) {
                return Err(syntara_core::error::SyntaraError::Forbidden(
                    format!("Required permission: {}", #perm)
                ));
            }
        }
    } else {
        quote! {}
    };

    let expanded = quote! {
        #fn_vis #fn_asyncness fn #fn_name(#fn_inputs) #fn_output {
            #role_check
            #permission_check
            #fn_block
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

#[proc_macro_derive(Event, attributes(event))]
pub fn derive_event(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let event_name = to_snake_case(&name.to_string());

    let expanded = quote! {
        impl ::syntara_core::events::Event for #name {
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
    if s.ends_with('s')
        || s.ends_with("sh")
        || s.ends_with("ch")
        || s.ends_with('x')
        || s.ends_with('z')
    {
        format!("{s}es")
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
