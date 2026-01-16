use librosa_alternative_backend::io::load_file;

#[test]
fn test_load_file_no_error() {
    let result = load_file("../testfiles/440hz.wav");
    assert!(result.is_ok());
}
