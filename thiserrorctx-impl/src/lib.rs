use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::{parse_macro_input, ItemEnum, Meta, Expr, Lit, ExprLit, Token};
use syn::punctuated::Punctuated;

#[proc_macro_attribute]
pub fn context_error(args: TokenStream, input: TokenStream) -> TokenStream {    
    let mut input_enum = parse_macro_input!(input as ItemEnum);
    assert!(input_enum.generics.params.is_empty(), "Generics are not supported yet");

    let enum_name = &input_enum.ident;
    let vis = &input_enum.vis;

    // 提取宏参数信息 (result 名称自定义)
    let args_parsed = {
        let parser = Punctuated::<Meta, Token![,]>::parse_terminated;
        parser.parse(args).expect("Failed to parse macro arguments")
    };

    let mut custom_res_name = None;
    for meta in args_parsed {
        if let Meta::NameValue(nv) = meta {
            if nv.path.is_ident("result") {
                if let Expr::Lit(ExprLit { lit: Lit::Str(lit), .. }) = nv.value {
                    custom_res_name = Some(format_ident!("{}", lit.value()));
                }
            }
        }
    }

    let enum_name_str = enum_name.to_string();
    let result_name = if enum_name_str.ends_with("Error") {
        let stem = &enum_name_str[..enum_name_str.len() - 5];
        custom_res_name.unwrap_or_else(|| format_ident!("{}Result", stem))
    } else {
        custom_res_name.unwrap_or_else(|| format_ident!("{}Result", enum_name_str))
    };

    let display_struct_name = format_ident!("__{}ContextDisplay", enum_name);

    // 插入 Context 变体 (移除了 backtrace 字段)
    let context_variant: syn::Variant = syn::parse_quote! {
        #[error("{}", #display_struct_name(.err, .contexts))]
        Context {
            #[source]
            err: Box<Self>,
            contexts: Vec<String>,
        }
    };
    input_enum.variants.push(context_variant);

    let expanded = quote! {
        #[derive(Debug, ::thiserror::Error)]
        #input_enum

        #[doc(hidden)]
        #vis struct #display_struct_name<'a>(&'a Box<#enum_name>, &'a Vec<String>);

        #vis type #result_name<T> = std::result::Result<T, #enum_name>;

        impl<'a> std::fmt::Display for #display_struct_name<'a> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if self.1.is_empty() {
                    return write!(f, "{}", self.0);
                }
                for ctx in self.1.iter().rev() {
                    writeln!(f, "{}", ctx)?;
                    write!(f, "  ↳ ")?;
                }
                write!(f, "{}", self.0)
            }
        }

        impl<T, E> thiserrorctx::Context<#enum_name> for std::result::Result<T, E>
        where
            E: Into<#enum_name>,
        {
            type Ok = T;

            fn context<C>(self, ctx: C) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static,
            {
                self.map_err(|e| {
                    let err: #enum_name = e.into();
                    match err {
                        #enum_name::Context { mut contexts, err } => {
                            contexts.push(ctx.to_string());
                            #enum_name::Context { contexts, err }
                        }
                        other => {
                            #enum_name::Context {
                                contexts: vec![ctx.to_string()],
                                err: Box::new(other),
                            }
                        }
                    }
                })
            }

            fn with_context<C, F>(self, f: F) -> #result_name<T>
            where
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C,
            {
                self.map_err(|e| {
                    let err: #enum_name = e.into();
                    match err {
                        #enum_name::Context { mut contexts, err } => {
                            contexts.push(f().to_string());
                            #enum_name::Context { contexts, err }
                        }
                        other => {
                            #enum_name::Context {
                                contexts: vec![f().to_string()],
                                err: Box::new(other),
                            }
                        }
                    }
                })
            }
        }

        impl #enum_name {
            pub fn context<C>(self, ctx: C) -> Self
            where
                C: std::fmt::Display + Send + Sync + 'static,
            {
                match self {
                    Self::Context { mut contexts, err } => {
                        contexts.push(ctx.to_string());
                        Self::Context { contexts, err }
                    }
                    other => Self::Context {
                        contexts: vec![ctx.to_string()],
                        err: Box::new(other),
                    },
                }
            }
        
            pub fn with_context<C, F>(self, f: F) -> Self
            where
                C: std::fmt::Display + Send + Sync + 'static,
                F: FnOnce() -> C,
            {
                self.context(f())
            }

            pub fn root_cause(&self) -> &Self {
                match self {
                    Self::Context { err, .. } => err.as_ref(),
                    _ => self
                }
            }

            pub fn into_root_cause(self) -> Self {
                match self {
                    Self::Context { err, .. } => *err,
                    _ => self,
                }
            }

            pub fn contexts(&self) -> &[String] {
                match self {
                    Self::Context { contexts, .. } => contexts.as_slice(),
                    _ => &[], 
                }
            }
        }
    };

    TokenStream::from(expanded)
}