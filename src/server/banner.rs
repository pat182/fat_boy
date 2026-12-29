use chrono::Local;
pub fn display(address: &str, workers: usize) {
    let now = Local::now().format("%Y-%m-%d %H:%M:%S");

    println!(
        r#"
  ______     _   _____
  ███████╗ █████╗ ████████╗██████╗  ██████╗ ██╗   ██╗
  ██╔════╝██╔══██╗╚══██╔══╝██╔══██╗██╔═══██╗╚██╗ ██╔╝
  █████╗  ███████║   ██║   ██████╔╝██║   ██║ ╚████╔╝
  ██╔══╝  ██╔══██║   ██║   ██╔══██╗██║   ██║  ╚██╔╝
  ██║     ██║  ██║   ██║   ██████╔╝╚██████╔╝   ██║
  ╚═╝     ╚═╝  ╚═╝   ╚═╝   ╚═════╝  ╚═════╝    ╚═╝

  --------------------------------
             HTTP SERVER
  --------------------------------

  Status       : RUNNING
  Started      : {now}
  Address      : http://{address}
  Workers      : {workers}
  Framework    : FatBoy

  Ready to accept connections...

"#
    );
}