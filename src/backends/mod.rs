macro_rules! include {
    ($name: ident, $feature: literal) => {
        #[cfg(feature = $feature)]
        mod $name;

        #[cfg(feature = $feature)]
        pub use $name::*;
    };
}

include!(b_crossterm, "backend_crossterm");
