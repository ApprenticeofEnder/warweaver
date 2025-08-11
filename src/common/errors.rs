pub fn error_mapper<E: std::fmt::Display>(message: String) -> impl Fn(E) -> loco_rs::Error {
    move |e| loco_rs::Error::string(&format!("{}: {}", message, e))
}
