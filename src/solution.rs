pub trait Solution {
    fn get_solution(&self, part_one: bool) -> Result<Option<Box<str>>, Box<dyn std::error::Error>>;
}
