#[macro_export]
macro_rules! decl_get_and_set {
    ($stat: ident, $type: ty) => {
        pastey::paste! {
            fn [<get_ $stat>](&self) -> $type;
            fn [<set_ $stat>](&mut self, amount: $type);

        }
    };
}

#[macro_export]
macro_rules! get_and_set {
    ($stat: ident, $type: ty) => {
        pastey::paste! {
            #[allow(dead_code)]
            fn [<get_ $stat>](&self) -> $type {
                self.$stat.clone()
            }

            #[allow(dead_code)]
            fn [<set_ $stat>](&mut self, amount: $type) {
                self.$stat = amount
            }

        }
    };
}
