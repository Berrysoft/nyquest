use jni::{vm::JavaVM, Env};

pub use jni::errors::{Error as JniError, Result as JniResult};

pub fn vm_exec<F, R, E>(f: F) -> Result<R, E>
where
    F: FnOnce(&mut Env<'_>) -> Result<R, E>,
    E: From<JniError>,
{
    let vm = JavaVM::singleton()?;
    vm.attach_current_thread::<_, R, E>(f)
}
