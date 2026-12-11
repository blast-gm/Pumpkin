use std::fs;
use std::path::Path;

use heck::ToPascalCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

/// Builds the `minecraft:dispense_behavior` registry (new in 26.4, `Registries.DISPENSE_BEHAVIOR`).
/// Pumpkin stores each entry only by its registry key; the dispatch logic the entries describe
/// isn't ported, so the JSON content of each file isn't parsed here.
pub fn build() -> TokenStream {
    let dir = Path::new("../../assets/datapack/data/minecraft/dispense_behavior");

    let mut entries = fs::read_dir(dir)
        .expect("read dispense_behavior dir")
        .filter_map(Result::ok)
        .collect::<Vec<_>>();
    entries.sort_by_key(|e| e.file_name());

    let mut enum_variants = Vec::new();
    let mut from_name_arms = Vec::new();
    let mut to_name_arms = Vec::new();
    let mut all_idents = Vec::new();

    for entry in entries {
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext == "json") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let variant_name = format_ident!("{}", stem.to_pascal_case());
        let namespaced = format!("minecraft:{stem}");

        enum_variants.push(quote! { #variant_name, });
        from_name_arms.push(quote! {
            #namespaced | #stem => Some(Self::#variant_name),
        });
        to_name_arms.push(quote! {
            Self::#variant_name => #namespaced,
        });
        all_idents.push(quote! { Self::#variant_name });
    }

    quote! {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u32)]
        pub enum DispenseBehavior {
            #( #enum_variants )*
        }

        impl DispenseBehavior {
            #[doc = "Returns the dispense behavior from a resource name (bare or namespaced)."]
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    #( #from_name_arms )*
                    _ => None,
                }
            }

            #[doc = "Returns the numeric ID of the dispense behavior in the synced registry."]
            #[must_use]
            pub const fn id(&self) -> u32 {
                *self as u32
            }

            #[doc = "Returns the fully-qualified resource name of the dispense behavior."]
            #[must_use]
            pub const fn to_name(&self) -> &'static str {
                match self {
                    #( #to_name_arms )*
                }
            }

            #[doc = "Returns all dispense behaviors."]
            #[must_use]
            pub const fn all() -> &'static [Self] {
                &[
                    #( #all_idents ),*
                ]
            }
        }
    }
}
