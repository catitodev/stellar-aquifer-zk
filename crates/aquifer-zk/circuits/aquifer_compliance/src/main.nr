// Circuito de compliance hídrica
// Prova que a média de 30 leituras de turbidez está dentro do threshold
// sem revelar as leituras individuais

fn compute_average(readings: [Field; 30]) -> Field {
    let mut sum: Field = 0;
    for i in 0..30 {
        sum += readings[i];
    }
    sum / 30
}

fn main(
    readings: [Field; 30],
    threshold: pub Field,
) -> pub Field {
    let avg = compute_average(readings);

    // Sanity: média >= 2 (evita leituras triviais/zeradas)
    assert(avg as u64 >= 2, "avg below sanity minimum");

    // Compliance: média <= threshold
    assert(avg as u64 <= threshold as u64, "avg exceeds threshold");

    // Retorna hash de compliance como output público
    let hash = std::hash::poseidon2::Poseidon2::hash([avg, threshold], 2);
    hash
}

#[test]
fn test_valid_compliance() {
    // 30 leituras com valor 10, threshold 15
    let readings = [10; 30];
    let threshold: Field = 15;
    let result = main(readings, threshold);
    // Hash deve ser determinístico para mesmos inputs
    let expected = std::hash::poseidon2::Poseidon2::hash([10, 15], 2);
    assert(result == expected);
}

#[test]
fn test_boundary_compliance() {
    // Média exatamente igual ao threshold
    let readings = [5; 30];
    let threshold: Field = 5;
    let result = main(readings, threshold);
    let expected = std::hash::poseidon2::Poseidon2::hash([5, 5], 2);
    assert(result == expected);
}

#[test(should_fail_with = "avg exceeds threshold")]
fn test_non_compliant() {
    // Média (20) > threshold (10)
    let readings = [20; 30];
    let threshold: Field = 10;
    let _ = main(readings, threshold);
}

#[test(should_fail_with = "avg below sanity minimum")]
fn test_sanity_check_zero() {
    // Média (1) < 2 — falha sanity
    let readings = [1; 30];
    let threshold: Field = 100;
    let _ = main(readings, threshold);
}
