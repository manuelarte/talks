const FOO: &str = "foo";

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct User {
    name: String,
    surname: String,
}
