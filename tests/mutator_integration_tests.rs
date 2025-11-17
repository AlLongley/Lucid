//! Integration tests for mutator functionality
//!
//! These tests verify that mutators work correctly end-to-end

use lucid::config::Config;
use lucid::corpus::Corpus;
use lucid::mutators::{create_mutator, Mutator};
use tempfile::TempDir;

/// Helper to create a test config with temporary directories
fn create_test_config() -> (Config, TempDir) {
    let temp_dir = TempDir::new().unwrap();
    let output_dir = temp_dir.path().to_str().unwrap().to_string();

    let config = Config {
        input_max_size: 1024,
        input_signature: "0123456789ABCDEF0123456789ABCDEF".to_string(),
        verbose: false,
        dryrun: false,
        bochs_image: "/tmp/bochs".to_string(),
        bochs_args: vec![],
        mutator_seed: Some(12345),
        seeds_dir: None,
        output_dir,
        output_limit: 10_000_000,
        stat_interval: 1000,
        sync_interval: 60,
        icount_timeout: 1_000_000,
        num_fuzzers: 1,
        mutator: "toy".to_string(),
        starved_threshold: 3600,
        default_starved_threshold: 3600,
        colorize: false,
    };

    (config, temp_dir)
}

#[test]
fn test_mutator_factory_toy() {
    let mutator = create_mutator("toy", Some(12345), 1024);
    assert!(mutator.is_ok());
}

#[test]
fn test_mutator_factory_netlink() {
    let mutator = create_mutator("netlink", Some(12345), 65672);
    assert!(mutator.is_ok());
}

#[test]
fn test_mutator_factory_invalid() {
    let mutator = create_mutator("invalid", Some(12345), 1024);
    assert!(mutator.is_err());
}

#[test]
fn test_toy_mutator_full_cycle() {
    let (config, _temp_dir) = create_test_config();
    let mut corpus = Corpus::new(&config).unwrap();

    // Add some seed inputs
    for i in 0..5 {
        let input = vec![i as u8; 32];
        corpus.save_input(&input);
    }

    let mut mutator = create_mutator("toy", Some(12345), 1024).unwrap();

    // Perform multiple mutations
    for _ in 0..100 {
        let result = mutator.mutate(&mut corpus);
        assert!(result.is_ok());

        let input = mutator.get_input();
        assert!(!input.is_empty());
        assert!(input.len() <= 1024);
    }
}

#[test]
fn test_corpus_and_mutator_integration() {
    let (config, _temp_dir) = create_test_config();
    let mut corpus = Corpus::new(&config).unwrap();

    let mut mutator = create_mutator("toy", Some(12345), 1024).unwrap();

    // Generate initial inputs
    for _ in 0..10 {
        let result = mutator.mutate(&mut corpus);
        assert!(result.is_ok());

        let input = mutator.get_input();
        corpus.save_input(&input);
    }

    assert_eq!(corpus.num_inputs(), 10);

    // Continue mutating with populated corpus
    for _ in 0..20 {
        let result = mutator.mutate(&mut corpus);
        assert!(result.is_ok());

        let input = mutator.get_input();
        assert!(!input.is_empty());
    }
}

#[test]
fn test_redqueen_workflow() {
    let (config, _temp_dir) = create_test_config();
    let mut corpus = Corpus::new(&config).unwrap();

    // Add a seed input
    let seed = vec![0x41, 0x42, 0x43, 0x44];
    corpus.save_input(&seed);

    let mut mutator = create_mutator("toy", Some(12345), 1024).unwrap();

    // Generate an input
    mutator.mutate(&mut corpus).unwrap();

    // Extract Redqueen fields
    mutator.extract_redqueen_fields();
    assert!(mutator.num_redqueen_fields() > 0);

    // Modify a field (simulating Redqueen colorization)
    let field = mutator.get_redqueen_field(0).unwrap();
    let modified = vec![field[0].wrapping_add(1); field.len()];
    mutator.set_redqueen_field(0, modified).unwrap();

    // Reassemble
    let result = mutator.reassemble_redqueen_fields();
    assert!(result.is_ok());

    let new_input = mutator.get_input();
    assert!(!new_input.is_empty());
}

#[test]
fn test_coverage_feedback_integration() {
    let (config, _temp_dir) = create_test_config();
    let mut corpus = Corpus::new(&config).unwrap();

    let mut mutator = create_mutator("toy", Some(12345), 1024).unwrap();

    // Generate input
    mutator.mutate(&mut corpus).unwrap();
    let input1 = mutator.get_input();

    // Simulate finding new coverage
    mutator.found_coverage(true);
    assert!(mutator.new_coverage());

    // Mutate again (behavior might change based on coverage)
    mutator.mutate(&mut corpus).unwrap();
    let input2 = mutator.get_input();

    assert!(!input1.is_empty());
    assert!(!input2.is_empty());
}

#[test]
fn test_deterministic_mutations_with_seed() {
    let (config, _temp_dir) = create_test_config();
    let mut corpus1 = Corpus::new(&config).unwrap();
    let mut corpus2 = Corpus::new(&config).unwrap();

    // Add same seed to both
    let seed = vec![0x01, 0x02, 0x03, 0x04];
    corpus1.save_input(&seed);
    corpus2.save_input(&seed);

    // Create two mutators with same seed
    let mut mutator1 = create_mutator("toy", Some(99999), 1024).unwrap();
    let mut mutator2 = create_mutator("toy", Some(99999), 1024).unwrap();

    // They should produce the same sequence of mutations
    for _ in 0..5 {
        mutator1.mutate(&mut corpus1).unwrap();
        mutator2.mutate(&mut corpus2).unwrap();

        let input1 = mutator1.get_input();
        let input2 = mutator2.get_input();

        assert_eq!(input1, input2, "Mutations should be deterministic with same seed");
    }
}
