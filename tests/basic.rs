use ::jwalk::{Parallelism, WalkDirGeneric};

#[test]
fn testsbasicrse68d7c370af64f94965befa499916de7() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(16)
        .build()
        .unwrap();
    let pool = ::triomphe::Arc::new(pool);

    let entries = WalkDirGeneric::<((), ()), ()>::new("A:/Programming/Rust/Projects/proc_kill/")
        .parallelism(Parallelism::RayonExistingPoolRaw {
            pool: pool.as_ptr(),
            busy_timeout: None,
        })
        .max_depth(2)
        .follow_links(true)
        .skip_hidden(false)
        .into_iter()
        .unwrap()
        .filter_map(|entry| entry.ok())
        .collect::<Vec<_>>()
        /* .count() */;
    /* ::tracy_tracing::msg!("entries: {}", entries); */
     dbg!(entries);
}
