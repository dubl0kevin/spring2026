use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;
use rand::{rng, RngExt};

// Define a special value that will signal termination
const TERMINATION_SIGNAL: i32 = -1;

fn main() {
    // Number of items each producer will produce
    const ITEM_COUNT: usize = 10;

    let (tx, rx) = mpsc::channel();
    let rx = Arc::new(Mutex::new(rx));

    let mut producer_handles = vec![];
    let mut consumer_handles = vec![];

    // Create 2 producer threads
    for id in 0..2 {
        let tx_clone = tx.clone();
        let handle = thread::spawn(move || {
            producer(id, tx_clone, ITEM_COUNT);
        });
        producer_handles.push(handle);
    }

    // Create 3 consumer threads
    for id in 0..3 {
        let rx_clone = Arc::clone(&rx);
        let handle = thread::spawn(move || {
            consumer(id, rx_clone);
        });
        consumer_handles.push(handle);
    }

    // Wait for producers to finish
    for handle in producer_handles {
        handle.join().unwrap();
    }

    println!("All producers finished. Sending termination signals...");

    // Send termination signal (one per consumer)
    for _ in 0..3 {
        tx.send(TERMINATION_SIGNAL).unwrap();
    }

    // Wait for consumers to finish
    for handle in consumer_handles {
        handle.join().unwrap();
    }

    println!("All items have been produced and consumed!");
}

// Producer function
fn producer(id: usize, tx: mpsc::Sender<i32>, item_count: usize) {
    let mut rng = rng();

    for i in 0..item_count {
        let num = rng.random_range(1..100);
        println!("Producer {} produced value {} (item {})", id, num, i);

        tx.send(num).unwrap();

        thread::sleep(Duration::from_millis(200));
    }

    println!("Producer {} finished producing.", id);
}

// Consumer function
fn consumer(id: usize, rx: Arc<Mutex<mpsc::Receiver<i32>>>) {
    loop {
        let value = rx.lock().unwrap().recv().unwrap();

        if value == TERMINATION_SIGNAL {
            println!("Consumer {} received termination signal. Exiting.", id);
            break;
        }

        println!("Consumer {} processing value {}", id, value);

        // Simulate processing
        thread::sleep(Duration::from_millis(300));
    }
}