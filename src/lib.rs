use pyo3::prelude::*;
use libc::{mount, c_char};
use std::ffi::CString;

#[pyfunction]
fn mount_fs(source: &str, target: &str, fstype: &str) -> PyResult<()> {
    let c_source = CString::new(source).map_err(|_| pyo3::exceptions::PyValueError::new_err("Invalid source"))?;
    let c_target = CString::new(target).map_err(|_| pyo3::exceptions::PyValueError::new_err("Invalid target"))?;
    let c_fstype = CString::new(fstype).map_err(|_| pyo3::exceptions::PyValueError::new_err("Invalid fstype"))?;

    let res = unsafe {
        mount(
            c_source.as_ptr() as *const c_char,
            c_target.as_ptr() as *const c_char,
            c_fstype.as_ptr() as *const c_char,
            0,
            std::ptr::null(),
        )
    };

    if res == 0 {
        Ok(())
    } else {
        Err(pyo3::exceptions::PyOSError::new_err("Mount işlemi başarısız!"))
    }
}

// 0.29+ versiyonlarında pymodule argüman almaz
#[pymodule]
fn pymount_javav12(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(mount_fs, m)?)?;
    Ok(())
}