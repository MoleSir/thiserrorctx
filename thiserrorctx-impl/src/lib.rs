use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, ItemEnum};

#[proc_macro_attribute]
pub fn error(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input_enum = parse_macro_input!(input as ItemEnum);

    let enum_name = &input_enum.ident;
    let vis = &input_enum.vis;

    // new ctx err name
    let ctx_err_name = format_ident!("{}Ctx", enum_name);
    
    // Result type name
    let enum_name_str = enum_name.to_string();
    let result_name = if enum_name_str.ends_with("Error") {
        format_ident!("{}Result", &enum_name_str[..enum_name_str.len() - 5])
    } else {
        format_ident!("{}Result", enum_name)
    };

    let expanded = quote! {
        #[derive(Debug, ::thiserrorctx::thiserror::Error)] 
        #input_enum

        #[derive(Debug)]
        #vis struct #ctx_err_name {
            pub context: Vec<String>,
            pub error: #enum_name,
        }

        impl std::fmt::Display for #ctx_err_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                for ctx in &self.context {
                    write!(f, "{}: ", ctx)?;
                }
                write!(f, "{}", self.error)
            }
        }

        impl std::error::Error for #ctx_err_name {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                self.error.source()
            }
        }

        impl From<#enum_name> for #ctx_err_name {
            fn from(error: #enum_name) -> Self {
                Self {
                    context: vec![],
                    error,
                }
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
                    err_ctx.context.push(ctx.to_string());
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
                    err_ctx.context.push(f().to_string());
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
                    e.context.push(ctx.to_string());
                    e
                })
            }

            fn with_context<C, F>(self, f: F) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C
            {
                self.map_err(|mut e| {
                    e.context.push(f().to_string());
                    e
                })
            }
        }
    };

    let s = TokenStream::from(expanded);

    // panic!("{}", s);

    s
}