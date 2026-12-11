#[derive(Clone, Debug, Default)]
pub struct Request {
    pub appstream_id:   String,
    pub created:        u64,
    pub plugin:         String,
    pub request_kind:   u32,
    pub update_message: String,
}

bitflags! {
    /// Describes attributes of a release.
    #[derive(Copy, Clone, Debug,  PartialEq, Eq)]
    pub struct RequestFlags: u64 {
        // Use a generic (translated) request message.
        const ALLOW_GENERIC_MESSAGE = 1 << 0;
        // Use a generic (translated) request image.
        const ALLOW_GENERIC_IMAGE  = 1 << 1;
        // Device requires a non-generic interaction with custom non-translatable text.
        const NON_GENERIC_MESSAGE  = 1 << 2;
        /// Device requires to show the user a custom image for the action to make sense.
        const NON_GENERIC_IMAGE    = 1 << 3;
    }
}

impl Default for RequestFlags {
    fn default() -> Self { RequestFlags::empty() }
}
