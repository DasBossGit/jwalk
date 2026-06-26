use ::rand::rng;
use ::rand::seq::SliceRandom;
use ::std::time::Duration;

use ::jwalk::WalkDirGeneric;
#[cfg(target_os = "windows")]
const DIR: &str = "A:/Programming/Rust/Projects/proc_kill/target/debug/";
#[cfg(target_os = "linux")]
const DIR: &str = "/mnt/a/Programming/Rust/Projects/proc_kill/target/debug/";
const SKIP_HIDDEN: bool = false;
const FOLLOW_LINKS: bool = false;

fn continous_guaranteed(pool: &rayon::ThreadPool) -> Duration {
    let elapsed = pool.install(|| {
        let inst = ::std::time::Instant::now();

        WalkDirGeneric::new(DIR)
            .skip_hidden(SKIP_HIDDEN)
            .follow_links(FOLLOW_LINKS)
            .into_guaranteed_iter()
            .for_each(|_| {});

        inst.elapsed()
    });

    elapsed
}

fn continous(pool: &rayon::ThreadPool) -> Duration {
    let elapsed = pool.install(|| {
        let inst = ::std::time::Instant::now();

        WalkDir::new(DIR)
            .skip_hidden(SKIP_HIDDEN)
            .follow_links(FOLLOW_LINKS)
            .into_iter()
            .filter_map(Result::ok)
            .for_each(|_| {});

        inst.elapsed()
    });

    elapsed
}

fn batched<const BATCH_SIZE: usize>(pool: &rayon::ThreadPool) -> Duration {
    let elapsed = pool.install(|| {
        let inst = ::std::time::Instant::now();

        let mut iter = WalkDir::new(DIR)
            .skip_hidden(SKIP_HIDDEN)
            .follow_links(FOLLOW_LINKS)
            .into_iter()
            .filter_map(Result::ok);
        let iter = iter.by_ref();

        loop {
            let batch = iter.take(BATCH_SIZE).collect::<Box<[_]>>();
            if batch.is_empty() {
                break;
            }

            let _ = ::std::hint::black_box(batch);
        }

        inst.elapsed()
    });

    elapsed
}

#[test]
#[allow(unused)]
fn teststimers3ba82b9e72dc4168b6abe30b9a7dedf3() {
    /*     {
        tracing::subscriber::set_global_default(::tracing_subscriber::layer::SubscriberExt::with(
            tracing_subscriber::registry(),
            tracing_tracy::TracyLayer::default(),
        ))
        .expect("setup tracy layer");
    } */

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(32)
        .build()
        .expect("build thread pool");
    let pool = ::std::sync::Arc::new(pool);

    {
        // Warm-up
        let _ = continous(&pool);
        let _ = batched::<32>(&pool);
        let _ = batched::<64>(&pool);
        let _ = batched::<128>(&pool);
        let _ = batched::<256>(&pool);
        let _ = batched::<512>(&pool);
    }

    macro_rules! benches {
        ($sample_size:expr, $sample_count:expr, $($bench:expr),* $(,)?) => {{
            assert!($sample_size > 0, "Number of sample_size must be greater than 0");
            assert!($sample_size <= 64, "Number of sample_size must be less than or equal to 64 (risk of overflowing stack)");

            let mut timings = [$(stringify!($bench)),+].map(|_| ("", Array::<Duration, $sample_size>::new()));

            for _ in 0..$sample_size {
                let mut timings = Box::into_raw(Box::new(timings.iter_mut()));
                macro_rules! bench {
                    ($fn:expr) => {{
                        Box::new({
                            let pool = pool.clone();
                            move || {
                                let timing = unsafe { (&mut *timings).next().unwrap_unchecked() };
                                timing.0 = stringify!($fn);

                                let elapsed = (0..$sample_count)
                                    .map(|_| $fn(&pool))
                                    .fold(Duration::ZERO, |acc, d| acc + d) / $sample_count as u32;
                                timing.1.push(elapsed).expect("Could not push timing");
                            }
                        }) as Box<dyn FnMut()>
                    }};
                }

                let mut v = [$(bench!($bench)),+];
                v.shuffle(&mut rng());

                v.into_iter().for_each(|mut f| f());
            }

            timings
        }};
    }

    let mut timings = benches!(
        24,
        4,
        continous,
        continous_guaranteed,
        /* batched::<32>,
        batched::<64>,
        batched::<128>,
        batched::<256>,
        batched::<512>, */
    );

    let mut timings = timings.map(|(name, timing)| {
        (
            name,
            timing.as_slice().iter().sum::<Duration>() / (timing.len() as u32),
            timing,
        )
    });

    timings.sort_by(|a, b| a.1.cmp(&b.1));

    let longest_name = timings
        .iter()
        .map(|(name, _, _)| name.len())
        .max()
        .unwrap_or(0);

    timings.into_iter().for_each(|(name, avg, timing)| {
        println!(
            "{:<longest_name$}: [avg: {avg:.4?}] - {}",
            name,
            timing
                .as_slice()
                .iter()
                .map(|d| format!("{:.2?}", d))
                .collect::<Vec<_>>()
                .join(", ")
        );
    });
}

use ::std::mem::MaybeUninit;

pub trait ArrayLike {
    type Item;
    const SIZE: usize;
}

impl<T, const N: usize> ArrayLike for [T; N] {
    type Item = T;

    const SIZE: usize = N;
}

pub struct Array<T, const N: usize> {
    len: usize,
    buffer: [MaybeUninit<T>; N],
}

impl<T, const N: usize> Array<T, N>
where
    [(); N]:,
{
    #[inline]
    pub fn new() -> Self {
        Self {
            len: 0,
            buffer: unsafe { MaybeUninit::uninit().assume_init() },
        }
    }

    #[inline]
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.buffer[self.len] = MaybeUninit::new(value);
        self.len += 1;
        Ok(())
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(unsafe { self.buffer[self.len].assume_init_read() })
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn is_full(&self) -> bool {
        self.len == N
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        unsafe { ::std::slice::from_raw_parts(self.buffer.as_ptr() as *const T, self.len) }
    }
}

impl<T, const N: usize> ::std::ops::Index<usize> for Array<T, N>
where
    [(); N]:,
{
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        assert!(index < self.len, "Index out of bounds");
        unsafe { self.buffer[index].assume_init_ref() }
    }
}

#[duplicate::duplicate_item(
    [
        Range [::core::ops::RangeFrom<usize>]
        idx [index]
        assertion [index.start < self.len]
        start [index.start]
        length [self.len - index.start]
    ]
    [
        Range [::core::ops::RangeTo<usize>]
        idx [index]
        assertion [index.end <= self.len]
        start [0]
        length [index.end]
    ]
    [
        Range [::core::ops::RangeFull]
        idx [_index]
        assertion [true]
        start [0]
        length [self.len]
    ]
    [
        Range [::core::ops::Range<usize>]
        idx [index]
        assertion [index.start < self.len && index.end <= self.len && index.start <= index.end]
        start [index.start]
        length [index.end - index.start]
    ]
    [
        Range [::core::ops::RangeInclusive<usize>]
        idx [index]
        assertion [*index.start() < self.len && *index.end() < self.len]
        start [*index.start()]
        length [*index.end() - *index.start() + 1]
    ]
    [
        Range [::core::ops::RangeToInclusive<usize>]
        idx [index]
        assertion [index.end < self.len]
        start [0]
        length [index.end + 1]
    ]
)]
impl<T, const N: usize> ::std::ops::Index<Range> for Array<T, N>
where
    [(); N]:,
{
    type Output = [T];

    #[inline]
    fn index(&self, idx: Range) -> &Self::Output {
        assert!(assertion, "Index out of bounds");
        unsafe { ::std::slice::from_raw_parts(self.buffer.as_ptr().add(start) as *const T, length) }
    }
}

impl<T, const N: usize> Array<T, N>
where
    [(); N]:,
{
    pub fn drain(&mut self) -> impl DoubleEndedIterator<Item = T> {
        let len = self.len;
        let new_array = unsafe { MaybeUninit::uninit().assume_init() };
        let old_buffer = ::std::mem::replace(&mut self.buffer, new_array);
        self.len = 0;
        old_buffer
            .into_iter()
            .take(len)
            .map(|item| unsafe { item.assume_init() })
    }
}
