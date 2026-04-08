pub use thiserror;
pub use thiserrorctx_impl::context_error;

/// 这个 Trait 是你之前定义的
pub trait Context<E> {
    type Ok;
    fn context<C>(self, ctx: C) -> Result<Self::Ok, E> where C: std::fmt::Display + Send + Sync + 'static;
    fn with_context<C, F>(self, f: F) -> Result<Self::Ok, E> where C: std::fmt::Display + Send + Sync + 'static, F: FnOnce() -> C;
}

/// 快速格式化附加 Context 宏 (替代 context_format!)
/// 
/// 用法: 
/// ctx!(std::fs::read_to_string("foo.txt"), "加载配置文件 {} 失败", path)?
#[macro_export]
macro_rules! ctx {
    ($err:expr, $($arg:tt)*) => {
        $err.with_context(|| format!($($arg)*))
    };
}

/// 快速提早退出并抛出带有 Context 的错误
/// 
/// 用法: 
/// bail!(MyError::E1, "用户 {} 权限不足", user.id);
#[macro_export]
macro_rules! bail {
    ($err:expr) => {
        return std::result::Result::Err($err.into())
    };
    ($err:expr, $($arg:tt)*) => {
        return std::result::Result::Err($err.with_context(|| format!($($arg)*)))
    };
}

/// 条件断言，如果不满足就直接抛出错误
///
/// 用法:
/// ensure!(user.is_admin(), MyError::E1, "非法请求，需要 Admin");
#[macro_export]
macro_rules! ensure {
    ($cond:expr, $err:expr) => {
        if !($cond) {
            $crate::bail!($err);
        }
    };
    ($cond:expr, $err:expr, $($arg:tt)*) => {
        if !($cond) {
            $crate::bail!($err, $($arg)*);
        }
    };
}