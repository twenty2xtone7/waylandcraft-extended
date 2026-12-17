use crate::{
    WLCState,
    bridge::{java_types::BridgeError, utils::jptr_to_instance},
};
use jni::{
    Env,
    objects::{JClass, JString},
    sys::jlong,
};

/* Text last read from the guest application that owns the selection.
 * Returns null when no client owns the selection or it offered no text.
 */
pub fn clipboard_get_text<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    instance: jlong,
) -> Result<JString<'local>, BridgeError> {
    let instance = jptr_to_instance!(instance)?;

    match instance.state.data.guest_clipboard_text() {
        Some(text) => Ok(JString::new(env, &text)?),
        None => Ok(JString::null()),
    }
}

/* Host side copy. The text becomes the selection served to guest clients. */
pub fn clipboard_set_text<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    instance: jlong,
    text: JString<'local>,
) -> Result<(), BridgeError> {
    let instance = jptr_to_instance!(instance)?;
    let text: String = env.get_string(&text)?.into();

    instance.state.data.set_host_clipboard(text);

    Ok(())
}
