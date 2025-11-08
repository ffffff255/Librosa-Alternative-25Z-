use backend::io::load_file;

#[test]
fn test_load_file_no_error() {
    let result = load_file("/home/sikora/Downloads/440hz.wav");
    assert!(result.is_ok());
}
