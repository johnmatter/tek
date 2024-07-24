use std::ffi::{CString, c_void};

pub mod bound;
#[cfg(test)] mod test;

pub struct Host(*mut self::bound::SuilHost);

pub struct Instance(*mut self::bound::SuilInstance);

pub struct Controller(*mut self::bound::SuilController);

impl Host {
    pub fn new () -> Self {
        //let write = std::ptr::null();
        //let index = std::ptr::null();
        //let subscribe = std::ptr::null();
        //let unsubscribe = std::ptr::null();
        Self(unsafe {
            bound::suil_init(&mut 0, std::ptr::null_mut(), 0);
            bound::suil_host_new(
                Some(Self::write),
                Some(Self::index),
                Some(Self::subscribe),
                Some(Self::unsubscribe),
            )
        })
    }
    unsafe extern "C" fn write (
        _: *mut c_void, _: u32, _: u32, _: u32, _: *const c_void
    ) {}
    unsafe extern "C" fn index (
        _: *mut c_void, _: *const i8
    ) -> u32 {0}
    unsafe extern "C" fn subscribe (
        _: *mut c_void, _: u32, _: u32, _: *const *const bound::LV2_Feature
    ) -> u32 {0}
    unsafe extern "C" fn unsubscribe (
        _: *mut c_void, _: u32, _: u32, _: *const *const bound::LV2_Feature
    ) -> u32 {0}
    fn set_touch_func (&self) {
        unimplemented!();
    }
    fn instance (
        &self,
        controller:         &Controller,
        container_type_uri: &str,
        plugin_uri:         &str,
        ui_uri:             &str,
        ui_type_uri:        &str,
        ui_bundle_path:     &str,
        ui_binary_path:     &str,
        features:           &[*const bound::LV2_Feature],
    ) -> Result<Instance, Box<dyn std::error::Error>> {
        let container_type_uri = CString::new(container_type_uri)?;
        let plugin_uri         = CString::new(plugin_uri)?;
        let ui_uri             = CString::new(ui_uri)?;
        let ui_type_uri        = CString::new(ui_type_uri)?;
        let ui_bundle_path     = CString::new(ui_bundle_path)?;
        let ui_binary_path     = CString::new(ui_binary_path)?;
        Ok(Instance(unsafe {
            bound::suil_instance_new(
                self.0,
                *controller.0,
                container_type_uri.into_raw(),
                plugin_uri.into_raw(),
                ui_uri.into_raw(),
                ui_type_uri.into_raw(),
                ui_bundle_path.into_raw(),
                ui_binary_path.into_raw(),
                features.as_ptr()
            )
        }))
    }
}

impl Drop for Host {
    fn drop (&mut self) -> () {
        unsafe {
            bound::suil_host_free(self.0)
        }
    }
}

impl Drop for Instance {
    fn drop (&mut self) -> () {
        unsafe {
            bound::suil_instance_free(self.0)
        }
    }
}
