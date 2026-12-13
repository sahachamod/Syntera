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

    let expanded = quote! {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        #input

        impl syntara_orm::Model for #name {
            fn table_name() -> &'static str {
                #table
            }

            fn primary_key() -> &'static str {
                #pk
            }

            fn timestamps() -> bool {
                #timestamps
            }

            fn soft_deletes() -> bool {
                #soft_deletes
            }
        }
    };

    TokenStream::from(expanded)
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
        impl syntara_core::events::EventTrait for #name {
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
