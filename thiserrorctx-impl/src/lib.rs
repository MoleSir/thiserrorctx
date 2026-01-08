use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{parse_macro_input, ItemEnum, Meta, Expr, Lit, ExprLit, Token};
use syn::punctuated::Punctuated;

#[proc_macro_attribute]
pub fn context_error(args: TokenStream, input: TokenStream) -> TokenStream {
    let input_enum = parse_macro_input!(input as ItemEnum);
    let enum_name = &input_enum.ident;
    let vis = &input_enum.vis;

    // (ctxerror = "...", result = "...")
    let args_parsed = {
        let parser = Punctuated::<Meta, Token![,]>::parse_terminated;
        parser.parse(args).expect("Failed to parse macro arguments")
    };

    let mut custom_ctx_name = None;
    let mut custom_res_name = None;

    for meta in args_parsed {
        if let Meta::NameValue(nv) = meta {
            if nv.path.is_ident("ctxerror") {
                if let Expr::Lit(ExprLit { lit: Lit::Str(lit), .. }) = nv.value {
                    custom_ctx_name = Some(format_ident!("{}", lit.value()));
                }
            } 
            else if nv.path.is_ident("result") {
                if let Expr::Lit(ExprLit { lit: Lit::Str(lit), .. }) = nv.value {
                    custom_res_name = Some(format_ident!("{}", lit.value()));
                }
            }
        }
    }

    let enum_name_str = enum_name.to_string();
    if (custom_ctx_name.is_none() || custom_res_name.is_none()) && !enum_name_str.ends_with("Error") {
        panic!(
            "#[context_error]: Enum name '{}' must end with 'Error' to use auto-generated names (e.g., MyError). \
             Either rename your Enum or explicitly provide both 'name' and 'result' attributes.",
            enum_name_str
        );
    }

    let (ctx_err_name, result_name) = if enum_name_str.ends_with("Error") {
        let stem = &enum_name_str[..enum_name_str.len() - 5];
        (
            custom_ctx_name.unwrap_or_else(|| format_ident!("{}CtxError", stem)),
            custom_res_name.unwrap_or_else(|| format_ident!("{}Result", stem)),
        )
    } else {
        (
            custom_ctx_name.unwrap(), 
            custom_res_name.unwrap()
        )
    };

    // generate code
    let expanded = quote! {
        #[derive(Debug, ::thiserrorctx::thiserror::Error)] 
        #input_enum

        #[derive(Debug)]
        #vis struct #ctx_err_name {
            pub contexts: Vec<String>,
            pub error: #enum_name,
        }

        impl #ctx_err_name {
            pub fn wrap<T, E, C>(res: std::result::Result<T, E>, ctx: C) -> #result_name<T>
            where 
                E: Into<#enum_name>,
                C: std::fmt::Display + Send + Sync + 'static 
            {
                res.map_err(|e| {
                    let mut me = Self::from(e);
                    me.contexts.push(ctx.to_string());
                    me
                })
            }

            pub fn with_wrap<T, E, C, F>(res: std::result::Result<T, E>, f: F) -> #result_name<T>
            where 
                E: Into<#enum_name>,
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C
            {
                res.map_err(|e| {
                    let mut me = Self::from(e);
                    me.contexts.push(f().to_string());
                    me
                })
            }
        }

        impl std::fmt::Display for #ctx_err_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if self.contexts.is_empty() {
                    return write!(f, "{}", self.error);
                }

                for ctx in self.contexts.iter().rev() {
                    writeln!(f, "{}", ctx)?;
                    write!(f, "  ↳ ")?;
                }

                write!(f, "{}", self.error)
            }
        }

        impl std::error::Error for #ctx_err_name {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.error) 
            }
        }

        impl<T> From<T> for #ctx_err_name 
        where T: Into<#enum_name>
        {
            fn from(value: T) -> Self {
                Self { contexts: vec![], error: value.into() }
            }
        }

        #vis type #result_name<T> = std::result::Result<T, #ctx_err_name>;

        impl<T, E> thiserrorctx::Context<#ctx_err_name> for std::result::Result<T, E>
        where
            E: Into<#enum_name>,
        {
            type Ok = T;

            fn context<C>(self, ctx: C) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static
            {
                self.map_err(|e| {
                    let mut err_ctx = #ctx_err_name::from(e.into());
                    err_ctx.contexts.push(ctx.to_string());
                    err_ctx
                })
            }

            fn with_context<C, F>(self, f: F) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C
            {
                self.map_err(|e| {
                    let mut err_ctx = #ctx_err_name::from(e.into());
                    err_ctx.contexts.push(f().to_string());
                    err_ctx
                })
            }
        }

        impl<T> thiserrorctx::Context<#ctx_err_name> for std::result::Result<T, #ctx_err_name> {
            type Ok = T;

            fn context<C>(self, ctx: C) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static
            {
                self.map_err(|mut e| {
                    e.contexts.push(ctx.to_string());
                    e
                })
            }

            fn with_context<C, F>(self, f: F) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C
            {
                self.map_err(|mut e| {
                    e.contexts.push(f().to_string());
                    e
                })
            }
        }
    };

    TokenStream::from(expanded)
}