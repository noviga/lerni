/// Trait for types that can be converted into a vector of strings.
///
/// Implemented for [`&str`], [`String`], and tuples (up to 16 elements,
/// arbitrarily nested).
pub trait IntoStrings {
    /// Converts self into vector of strings.
    fn into_strings(self) -> Vec<String>;
}

impl IntoStrings for &str {
    fn into_strings(self) -> Vec<String> {
        vec![self.into()]
    }
}

impl IntoStrings for String {
    fn into_strings(self) -> Vec<String> {
        vec![self]
    }
}

macro_rules! impl_into_strings {
    ($($name:ident),+) => {
        impl<$($name: IntoStrings),+> IntoStrings for ($($name,)+) {
            #[allow(non_snake_case)]
            fn into_strings(self) -> Vec<String> {
                let ($($name,)+) = self;
                [$($name.into_strings()),+].concat()
            }
        }
    };
}

impl_into_strings!(A);
impl_into_strings!(A, B);
impl_into_strings!(A, B, C);
impl_into_strings!(A, B, C, D);
impl_into_strings!(A, B, C, D, E);
impl_into_strings!(A, B, C, D, E, F);
impl_into_strings!(A, B, C, D, E, F, G);
impl_into_strings!(A, B, C, D, E, F, G, H);
impl_into_strings!(A, B, C, D, E, F, G, H, I);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_into_strings!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn str_scalar() {
        assert_eq!("a".into_strings(), vec!["a"]);
    }

    #[test]
    fn string_scalar() {
        assert_eq!("a".to_string().into_strings(), vec!["a"]);
    }

    #[test]
    fn flat_tuples() {
        assert_eq!(("a",).into_strings(), vec!["a"]);
        assert_eq!(("a", "b").into_strings(), vec!["a", "b"]);
        let mix: (&str, String) = ("a", "b".to_string());
        assert_eq!(mix.into_strings(), vec!["a", "b"]);
    }

    #[test]
    fn nested_tuples() {
        let nested: ((&str, &str), (String,)) = (("a", "b"), ("c".to_string(),));
        assert_eq!(nested.into_strings(), vec!["a", "b", "c"]);
    }
}
