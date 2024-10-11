pub trait HardwareModule {
    fn tick(&mut self, tick_count: u128);
}
