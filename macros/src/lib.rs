use proc_macro::TokenStream;
use quote::quote;
use syn::{parse::Parse, punctuated::Punctuated, token::Bracket, *};

struct Input {
    vis: Option<Visibility>,
    ident: Ident,
    _equal: Token![=],
    _bracket_token: Bracket,
    inner: Punctuated<Ident, Token![,]>,
}

impl Parse for Input {
    fn parse(input: parse::ParseStream) -> Result<Self> {
        let content;
        Ok(Input {
            vis: input.parse().ok(),
            ident: input.parse()?,
            _equal: input.parse()?,
            _bracket_token: bracketed!(content in input),
            inner: content.parse_terminated(Ident::parse, Token![,])?,
        })
    }
}
/*
#[proc_macro]
pub fn register_function(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as Input);
    let literals: Vec<_> = input.inner.iter().map(|ident| ident.to_string()).collect();
    let func_pointers: Vec<_> = input
        .inner
        .iter()
        .map(|ident| quote!(#ident as usize))
        .collect();
    let ident = input.ident;
    let fn_ident = format_ident!("get_{}", ident.to_string().to_ascii_lowercase());
    let output = quote! {
        static #ident: ::phf::OrderedSet<&'static str> = ::phf::phf_ordered_set! {#(#literals),*};

        fn #fn_ident() -> Vec<usize> {
            let mut arr = Vec::with_capacity(#ident.len());
            #( arr.push(#func_pointers); )*
            arr
        }
    };
    output.into()
}
*/
#[proc_macro]
pub fn register_function(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as Input);
    let literals: Vec<_> = input.inner.iter().map(|ident| ident.to_string()).collect();
    let func_pointers: Vec<_> = input
        .inner
        .iter()
        .map(|ident| quote!(#ident as *const()))
        .collect();
    let vis = input.vis;
    let ident = input.ident;
    let output = quote! {
        #vis const #ident: ::phf::OrderedMap<&'static str,*const ()> = ::phf::phf_ordered_map! {#(#literals => #func_pointers),*};
    };
    output.into()
}
