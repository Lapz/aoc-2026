pub trait Solution<T = ()> {
    fn run(&self) -> Result<T, String>;
}
