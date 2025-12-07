use crate::ffi;
use glib::subclass::prelude::ObjectInterface;
use glib::translate::*;

glib::wrapper! {
    pub struct ObjectIter(ObjectInterface<ffi::JsonObjectIter>);
}

#[glib::object_interface]
impl ObjectInterface for ObjectIter {}
