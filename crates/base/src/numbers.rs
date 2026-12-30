#[macro_export]
macro_rules! number_ops {
    ($name:ident: $($op:ident)*) => { $($crate::number_ops!(@ $op $name);)* };
    (@ Add $name:ident) => { $crate::number_ops!(= Add add $name); };
    (@ Sub $name:ident) => { $crate::number_ops!(= Sub sub $name); };
    (@ AddAssign $name:ident) => {
        impl ::std::ops::AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, other: Self) {
                self.0 += other.0;
            }
        }
    };
    (@ SubAssign $name:ident) => {
        impl ::std::ops::SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, other: Self) {
                self.0 -= other.0;
            }
        }
    };
    (@ Mul $name:ident) => {
        impl ::std::ops::Mul<f32> for $name {
            type Output = Self;
            #[inline]
            fn mul(self, by: f32) -> Self {
                Self(self.0 * by)
            }
        }
    };
    (@ Div $name:ident) => {
        impl ::std::ops::Div<f32> for $name {
            type Output = Self;
            #[inline]
            fn div(self, by: f32) -> Self {
                Self(self.0 / by)
            }
        }
    };
    (@ DivAssign $name:ident) => {
        impl ::std::ops::DivAssign<f32> for $name {
            #[inline]
            fn div_assign(&mut self, by: f32) {
                self.0 /= by;
            }
        }
    };
    (@ Neg $name:ident) => {
        impl ::std::ops::Neg for $name {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }
    };
    (= $op:ident $call:ident $name:ident) => {
        impl ::std::ops::$op for $name {
            type Output = Self;
            #[inline]
            fn $call(self, other: Self) -> Self {
                Self(::std::ops::$op::$call(self.0, other.0))
            }
        }
    };
}

#[macro_export]
macro_rules! points_to {
    ([$($rules:tt)*] $name:ty => $inner:ty, $($field:tt)+) => {
        impl<$($rules)*> ::std::ops::Deref for $name {
            type Target = $inner;
            #[inline]
            fn deref(&self) -> &$inner {
                &self.$($field)+
            }
        }
    };
    (mut [$($rules:tt)*] $name:ty => $inner:ty, $($field:tt)+) => {
        $crate::points_to!([$($rules)*] $name => $inner, $($field)+);

        impl<$($rules)*> ::std::ops::DerefMut for $name {
            #[inline]
            fn deref_mut(&mut self) -> &mut $inner {
                &mut self.$($field)+
            }
        }
    };
}
