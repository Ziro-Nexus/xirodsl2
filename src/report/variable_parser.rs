// src/report/variable_parser.rs

use proc_macro2::TokenStream;
use quote::quote;
use quote::ToTokens;
use syn::Expr;
use syn::Ident;
use syn::parse::Parse;
use syn::parse::ParseStream;

pub struct VariableParser{
    variable_name: syn::Ident,
    assign_token: syn::Token![=>],
    value: syn::Expr,
}

impl Parse for VariableParser{
    fn parse(input: ParseStream) -> syn::Result<Self> {

        let variable_name: Ident = input.parse()?;
        let assign_token: syn::Token![=>] = input.parse()?;
        let value: Expr = input.parse()?;

        Ok(Self {
            variable_name,
            assign_token,
            value,

        })
    }
}

impl ToTokens for VariableParser{
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {

        let variable_name = &self.variable_name;
        let assign_token = &self.assign_token;
        let value = &self.value;

        tokens.extend(quote! {
            #variable_name
            #assign_token
            #value
        });
    }
}

impl VariableParser {
    pub fn translate(input: &str) -> Result<TokenStream, String> {
        let tokens = syn::parse_str::<VariableParser>(input);
        if let Err(e) = tokens {
            return Err(e.to_string().clone());
        }

        let tokens = tokens.unwrap();
        Ok(tokens.into_token_stream())
    }
}