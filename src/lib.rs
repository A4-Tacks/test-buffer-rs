#![doc = include_str!("../README.md")]

#[cfg(feature = "expect-test")]
pub mod test_utils {
    pub use expect_test::{
        expect,
        expect_file,
    };

    // NOTE: 如果 expect_test 自己加了这个trait, 那就用他的替换
    // disc: https://github.com/rust-lang/rust-analyzer/pull/23693
    pub trait ExpectSnapshot {
        fn assert_eq(&self, actual: &str);

        fn assert_debug_eq(&self, actual: &impl std::fmt::Debug);
    }

    impl ExpectSnapshot for expect_test::Expect {
        fn assert_eq(&self, actual: &str) {
            self.assert_eq(actual);
        }

        fn assert_debug_eq(&self, actual: &impl std::fmt::Debug) {
            self.assert_debug_eq(actual);
        }
    }

    impl ExpectSnapshot for expect_test::ExpectFile {
        fn assert_eq(&self, actual: &str) {
            self.assert_eq(actual);
        }

        fn assert_debug_eq(&self, actual: &impl std::fmt::Debug) {
            self.assert_debug_eq(actual);
        }
    }
}

/// Buffer used for testing, output buffer name and content during panic
#[derive(Clone, Default, Debug)]
pub struct TestBuffer {
    name: Option<String>,
    buffer: String,
    #[cfg(feature = "expect-test")]
    expect_checked: std::cell::Cell<bool>,
}

impl Drop for TestBuffer {
    fn drop(&mut self) {
        if std::thread::panicking() {
            println!("{}", self.desc())
        }
    }
}

impl std::fmt::Display for TestBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.buffer.fmt(f)
    }
}

macro_rules! impl_eqs {
    ($($ty:ty),*) => {
        $(
            impl PartialEq<$ty> for TestBuffer {
                fn eq(&self, other: &$ty) -> bool {
                    self.buffer == *other
                }
            }
            impl PartialEq<TestBuffer> for $ty {
                fn eq(&self, other: &TestBuffer) -> bool {
                    other.buffer == *self
                }
            }
        )*
    };
}
impl_eqs!(str, &str, String);

impl TestBuffer {
    /// Creates a unnamed new [`TestBuffer`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a named new [`TestBuffer`].
    pub fn with_name(name: impl ToString) -> Self {
        let mut this = Self::default();
        this.name = Some(name.to_string());
        this
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn as_str(&self) -> &str {
        &self.buffer
    }

    /// Returns the description of this [`TestBuffer`].
    ///
    /// When panic, this struct output description in drop
    pub fn desc(&self) -> String {
        let name = self.name().unwrap_or("<unnamed>");
        let kind = if std::thread::panicking() { " in panicking" } else { "" };

        #[allow(clippy::redundant_closure_call)] // reason = "low rust version format_args can't ref local"
        (|msg: std::fmt::Arguments<'_>| {
            #[cfg(feature = "expect-test")]
            if self.expect_checked.get() {
                return msg.to_string();
            }
            format!("{msg} <===\n{}", self.buffer)
        })(format_args!("===> TestBuffer {name} content preview{kind}"))
    }

    #[cfg(feature = "expect-test")]
    /// Quick method, uses for [`expect_test`]
    pub fn expect(&self, expect: impl test_utils::ExpectSnapshot) {
        self.expect_checked.set(true); // 不要太在意最大化 unwind safe 了, 反正是测试用的
        expect.assert_eq(self.as_str());
        self.expect_checked.take();
    }

    /// Use `write!` call this method.
    ///
    /// # Panics
    ///
    /// Panics if `args.fmt()` panic.
    ///
    /// # Examples
    ///
    /// ```
    /// use test_buffer::TestBuffer;
    ///
    /// let mut test_buffer = TestBuffer::new();
    /// write!(test_buffer, "foo");
    /// write!(test_buffer, "bar");
    /// assert_eq!(test_buffer, "foobar");
    /// ```
    pub fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        std::fmt::Write::write_fmt(&mut self.buffer, args).unwrap()
    }
}

impl std::ops::DerefMut for TestBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buffer
    }
}

impl std::ops::Deref for TestBuffer {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut buf = TestBuffer::new();
        assert_eq!(buf, "");
        write!(buf, "a");
        buf.clear();
        assert_eq!(buf, "");
    }

    #[test]
    #[should_panic]
    fn output_content() {
        let mut buf = TestBuffer::new();
        write!(buf, "buf content");
        panic!();
    }
}
