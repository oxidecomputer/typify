// Copyright 2025 Oxide Computer Company

//! cargo command to generate Rust code from a JSON Schema.

#![deny(missing_docs)]

use std::path::PathBuf;

use clap::{ArgGroup, Args, ValueEnum};
use color_eyre::eyre::{Context, Result, eyre};
use typify::typespace::TypespaceTrait;
use typify::typespace::settings::{ContainerType, TraitSpec};
use typify::{CrateVers, DateLibrary, TypeSpace, TypeSpaceSettings, UnknownPolicy};

/// A CLI for the `typify` crate that converts JSON Schema files to Rust code.
#[derive(Args)]
#[command(author, version, about)]
#[command(group(
    ArgGroup::new("build")
        .args(["builder", "no_builder"]),
))]
pub struct CliArgs {
    /// The input file to read from
    pub input: PathBuf,

    /// Whether to include a builder-style interface, this is the default.
    #[arg(short, long, default_value = "false", group = "build")]
    pub builder: bool,

    /// Inverse of `--builder`. When set the builder-style interface will not
    /// be included.
    #[arg(short = 'B', long, default_value = "false", group = "build")]
    pub no_builder: bool,

    /// Add an additional derive macro to apply to all defined types.
    #[arg(short = 'd', long = "additional-derive", value_name = "derive")]
    pub additional_derives: Vec<String>,

    /// Add an additional attribute to apply to all defined types.
    #[arg(short = 'a', long = "additional-attr", value_name = "attr")]
    pub additional_attrs: Vec<String>,

    /// The output file to write to. If not specified, the input file name will
    /// be used with a `.rs` extension.
    ///
    /// If `-` is specified, the output will be written to stdout.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Specify each crate@version that can be assumed to be in use for types
    /// found in the schema with the x-rust-type extension.
    #[arg(long = "crate")]
    crates: Vec<CrateSpec>,

    /// Specify the map like type to use.
    #[arg(long = "map-type")]
    map_type: Option<String>,

    /// Specify the policy unknown crates found in schemas with the
    /// x-rust-type extension.
    #[arg(
        long = "unknown-crates",
        value_parser = ["generate", "allow", "deny"]
    )]
    unknown_crates: Option<String>,

    /// Specify the library used to represent `date` and `date-time` formats.
    #[arg(
        long = "date-library",
        value_name = "library",
        value_enum,
        default_value_t
    )]
    date_library: DateLibraryArg,
}

impl CliArgs {
    /// Output path.
    pub fn output_path(&self) -> Option<PathBuf> {
        match &self.output {
            Some(output_path) => {
                if output_path == &PathBuf::from("-") {
                    None
                } else {
                    Some(output_path.clone())
                }
            }
            None => {
                let mut output = self.input.clone();
                output.set_extension("rs");
                Some(output)
            }
        }
    }

    /// Whether builder-style interface was selected.
    pub fn use_builder(&self) -> bool {
        !self.no_builder
    }
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum DateLibraryArg {
    #[default]
    Chrono = 0,
    Jiff = 1,
    String = 2,
}

impl From<DateLibraryArg> for DateLibrary {
    fn from(arg: DateLibraryArg) -> Self {
        match arg {
            DateLibraryArg::Chrono => DateLibrary::Chrono,
            DateLibraryArg::Jiff => DateLibrary::Jiff,
            DateLibraryArg::String => DateLibrary::String,
        }
    }
}

#[derive(Debug, Clone)]
struct CrateSpec {
    name: String,
    version: CrateVers,
    rename: Option<String>,
}

impl std::str::FromStr for CrateSpec {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn is_crate(s: &str) -> bool {
            s.starts_with(|cc: char| cc.is_alphabetic() || cc == '_')
                && !s.contains(|cc: char| !cc.is_alphanumeric() && cc != '-' && cc != '_')
        }

        fn convert(s: &str) -> Option<CrateSpec> {
            let (rename, s) = if let Some(ii) = s.find('=') {
                let rename = &s[..ii];
                let rest = &s[ii + 1..];
                if !is_crate(rename) {
                    return None;
                }
                (Some(rename.to_string()), rest)
            } else {
                (None, s)
            };

            let ii = s.find('@')?;
            let crate_str = &s[..ii];
            let vers_str = &s[ii + 1..];

            if !is_crate(crate_str) {
                return None;
            }
            let version = CrateVers::parse(vers_str)?;

            Some(CrateSpec {
                name: crate_str.to_string(),
                version,
                rename,
            })
        }

        convert(s).ok_or("crate specifier must be of the form 'cratename@version'")
    }
}

/// Generate Rust code for the selected JSON Schema.
pub fn convert(args: &CliArgs) -> Result<String> {
    let content = std::fs::read_to_string(&args.input)
        .wrap_err_with(|| format!("Failed to open input file: {}", args.input.display()))?;

    let schema = serde_json::from_str::<schemars::schema::RootSchema>(&content)
        .wrap_err("Failed to parse input file as JSON Schema")?;

    // For JSON Schema, a map key is always string-like, so any type a path
    // names can use the HashMap preset with the given type path. The parse is
    // checked here so a bad path is a CLI error rather than a panic inside
    // typespace.
    let map_type = args
        .map_type
        .as_deref()
        .map(|path| {
            syn::parse_str::<syn::Type>(path)
                .map(|_| ContainerType::hash_map().with_path(path))
                .map_err(|err| eyre!("invalid map type {path:?}: {err}"))
        })
        .transpose()
        .wrap_err("Invalid map type")?;

    // A derive names a trait typespace models or a foreign one; typespace
    // tells them apart. A bad name is a CLI error.
    let derives = args
        .additional_derives
        .iter()
        .map(|derive| {
            TraitSpec::parse(derive)
                .map(|tt| {
                    // We'll assume schemars 0.8 for backward compatibility.
                    if let TraitSpec::Known(TypespaceTrait::JsonSchema) = tt {
                        TraitSpec::Known(TypespaceTrait::JsonSchema08)
                    } else {
                        tt
                    }
                })
                .map_err(|err| eyre!("{err}"))
        })
        .collect::<Result<Vec<_>>>()
        .wrap_err("Invalid derive")?;

    let mut settings = TypeSpaceSettings::default();
    settings.map_typespace_settings(|mut typespace| {
        typespace = typespace.with_struct_builder(args.use_builder());
        for derive in derives {
            typespace = typespace.with_extra_required_trait(derive);
        }
        for attr in &args.additional_attrs {
            typespace = typespace.with_attr(attr.clone());
        }
        if let Some(map_type) = map_type {
            typespace = typespace.with_map_type(map_type);
        }
        typespace
    });

    for CrateSpec {
        name,
        version,
        rename,
    } in &args.crates
    {
        settings.with_crate(name, version.clone(), rename.as_ref());
    }

    if let Some(unknown_crates) = &args.unknown_crates {
        let unknown_crates = match unknown_crates.as_str() {
            "generate" => UnknownPolicy::Generate,
            "allow" => UnknownPolicy::Allow,
            "deny" => UnknownPolicy::Deny,
            _ => unreachable!(),
        };
        settings.with_unknown_crates(unknown_crates);
    }

    settings.with_date_library(args.date_library.into());

    let mut type_space = TypeSpace::new(&settings);
    type_space
        .add_root_schema(schema)
        .wrap_err("Schema conversion failed")?;

    let intro = "#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]
";

    let stream = type_space.to_stream().wrap_err("Type generation failed")?;
    let contents = format!("{intro}\n{stream}");

    let contents = rustfmt_wrapper::rustfmt(contents).wrap_err("Failed to format Rust code")?;

    Ok(contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_parsing_stdout() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: Some(PathBuf::from("-")),
            no_builder: false,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert_eq!(args.output_path(), None);
    }

    #[test]
    fn test_output_parsing_file() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: Some(PathBuf::from("some_file.rs")),
            no_builder: false,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert_eq!(args.output_path(), Some(PathBuf::from("some_file.rs")));
    }

    #[test]
    fn test_output_parsing_default() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: None,
            no_builder: false,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert_eq!(args.output_path(), Some(PathBuf::from("input.rs")));
    }

    #[test]
    fn test_use_btree_map() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: None,
            no_builder: false,
            crates: vec![],
            map_type: Some("::std::collections::BTreeMap".to_string()),
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert_eq!(
            args.map_type,
            Some("::std::collections::BTreeMap".to_string())
        );
    }

    #[test]
    fn test_builder_as_default_style() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: None,
            no_builder: false,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert!(args.use_builder());
    }

    #[test]
    fn test_no_builder() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: false,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: None,
            no_builder: true,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert!(!args.use_builder());
    }

    #[test]
    fn test_builder_opt_in() {
        let args = CliArgs {
            input: PathBuf::from("input.json"),
            builder: true,
            additional_derives: vec![],
            additional_attrs: vec![],
            output: None,
            no_builder: false,
            crates: vec![],
            map_type: None,
            unknown_crates: Default::default(),
            date_library: Default::default(),
        };

        assert!(args.use_builder());
    }
}
