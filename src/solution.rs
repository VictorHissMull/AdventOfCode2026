pub trait Solution {
    fn get_solution(&self, part_two: bool) -> Result<Box<str>, Box<dyn std::error::Error>>;
}
