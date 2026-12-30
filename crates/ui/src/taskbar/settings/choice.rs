macro_rules! choices {
    ($name:ident { $first:ident = $first_text:literal $(, $item:ident = $text:literal $(or $old:literal)?)* $(,)? }) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum $name {
            #[default]
            #[serde(rename = $first_text)]
            $first,
            $(#[serde(rename = $text $(, alias = $old)?)] $item,)*
        }

        impl $name {
            pub const ALL: &[Self] = &[Self::$first $(, Self::$item)*];

            pub fn name(self) -> &'static str {
                match self {
                    Self::$first => $first_text,
                    $(Self::$item => $text,)*
                }
            }
        }
    };
}
pub(crate) use choices;
