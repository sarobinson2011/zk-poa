use poseidon::poseidon::bn254::hash_2;

fn main(record: [u8; 9], engagement_nonce: pub Field, commitment: pub Field) {
    for index in 0..2 {
        let byte = record[index];
        assert((byte >= 65) & (byte <= 90), "prefix outside A-Z");
    }
    for index in 2..8 {
        let byte = record[index];
        assert((byte >= 48) & (byte <= 57), "digit outside 0-9");
    }
    let suffix = record[8];
    assert((suffix >= 65) & (suffix <= 68), "suffix outside A-D");
    assert(commitment == record_commitment(record, engagement_nonce), "commitment mismatch");
}

fn record_commitment(record: [u8; 9], engagement_nonce: Field) -> Field {
    // The fixed-width big-endian encoding occupies at most 72 bits in BN254.
    let mut packed: Field = 0;
    for index in 0..9 {
        packed = packed * 256 + record[index] as Field;
    }
    hash_2([packed, engagement_nonce])
}

global FIXTURE: [u8; 9] = [90, 88, 49, 50, 51, 52, 53, 54, 67];
global NONCE: Field = 42;
// Reference vectors use Circomlibjs 0.1.7 and the same two BN254 input fields.
global FIXTURE_COMMITMENT: Field =
    6958545427950619279852775692036485005206647729282102648794696450241985325239;

#[test]
fn accepts_reference_id() {
    main(FIXTURE, NONCE, FIXTURE_COMMITMENT);
}

#[test]
fn accepts_lowest_allowed_bytes() {
    main(
        [65, 65, 48, 48, 48, 48, 48, 48, 65],
        NONCE,
        4288459878782554048778392267648364624351206165503114086874389336106082784639,
    );
}

#[test]
fn accepts_highest_allowed_bytes() {
    main(
        [90, 90, 57, 57, 57, 57, 57, 57, 68],
        NONCE,
        8789375786685046482238932937266106642217101538890068067525510042849161794241,
    );
}

#[test(should_fail_with = "prefix outside A-Z")]
fn rejects_prefix_below_a() {
    let mut record = FIXTURE;
    record[0] = 64;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "prefix outside A-Z")]
fn rejects_prefix_above_z() {
    let mut record = FIXTURE;
    record[1] = 91;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "digit outside 0-9")]
fn rejects_digit_below_zero() {
    let mut record = FIXTURE;
    record[2] = 47;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "digit outside 0-9")]
fn rejects_digit_above_nine() {
    let mut record = FIXTURE;
    record[7] = 58;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "suffix outside A-D")]
fn rejects_suffix_below_a() {
    let mut record = FIXTURE;
    record[8] = 64;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "suffix outside A-D")]
fn rejects_suffix_above_d() {
    let mut record = FIXTURE;
    record[8] = 69;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "digit outside 0-9")]
fn rejects_non_ascii_byte() {
    let mut record = FIXTURE;
    record[5] = 255;
    main(record, NONCE, record_commitment(record, NONCE));
}

#[test(should_fail_with = "commitment mismatch")]
fn rejects_changed_nonce() {
    main(FIXTURE, NONCE + 1, FIXTURE_COMMITMENT);
}

#[test(should_fail_with = "commitment mismatch")]
fn rejects_changed_commitment() {
    main(FIXTURE, NONCE, FIXTURE_COMMITMENT + 1);
}
