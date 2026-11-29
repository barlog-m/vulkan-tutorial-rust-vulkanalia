pub fn num_actual_threads() -> usize {
    let physical_cores = num_cpus::get_physical();
    physical_cores.saturating_sub(1).max(1)
}