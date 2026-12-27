use crate::server;

#[test]
 fn test_parse_args_success() {
    let args = vec![
    String::from("fatboy"),
    String::from("127.0.0.1"),
    String::from("7878"),
    ];

    let result = server::FatBoyServer::parse_args(&args);

    assert_eq!(result.unwrap(), "127.0.0.1:7878");
}

#[test]
fn test_parse_args_missing_arguments() {
    let args = vec![
    String::from("fatboy"),
    ];

    let result = server::FatBoyServer::parse_args(&args);

    assert!(result.is_err());
}