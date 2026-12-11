use futures_util::StreamExt;
use fwupd_dbus::{Client, Signal};
use std::error::Error;
use std::process;

fn main() {
    zbus::block_on(async {
        if let Err(why) = main_().await {
            let mut error = format!("error: {}", why);
            let mut cause = why.source();
            while let Some(why) = cause {
                error.push_str(&format!("\n    caused by: {}", why));
                cause = why.source();
            }

            eprintln!("{}", error);
            process::exit(1);
        }
    })
}

async fn main_() -> Result<(), Box<dyn Error>> {
    let conn = zbus::Connection::system().await.unwrap();

    // Create a new dbus client connection.
    let fwupd = &Client::new()?;

    // Begin listening to signals in the background
    let background_fut = listen(&conn);

    let main_fut = async move {
        println!("Version: {}", fwupd.daemon_version()?);
        println!("Status: {:?}", fwupd.status()?);
        println!("Tainted: {}", fwupd.tainted()?);
        if let Ok(percent) = fwupd.percentage() {
            println!("Percentage; {}", percent);
        }

        // Fetch a list of supported devices.
        for device in fwupd.devices()? {
            println!("Device: {:#?}", device);

            if device.is_updateable() {
                if let Ok(upgrades) = fwupd.upgrades(&device) {
                    println!("  upgrades found");
                    for upgrade in upgrades {
                        println!("{:#?}", upgrade);
                    }
                } else {
                    println!("  no updates available");
                }

                if let Ok(downgrades) = fwupd.downgrades(&device) {
                    println!("  downgrades found");
                    for downgrade in downgrades {
                        println!("{:#?}", downgrade);
                    }
                }

                if let Ok(releases) = fwupd.releases(&device) {
                    println!("   releases found");
                    for release in releases {
                        println!("{:#?}", release);
                    }
                }
            } else {
                println!("  device not updateable");
            }
        }

        // Fetch a list of remotes, and update them.
        for remote in fwupd.remotes()? {
            println!("{:#?}", remote);

            remote.update_metadata(fwupd)?;
        }

        Ok(())
    };

    futures_util::future::join(background_fut, main_fut).await.1
}

async fn listen(conn: &zbus::Connection) {
    if let Ok(fwupd) = Client::new() {
        // Listen for signals received by the daemon.
        let mut signals = std::pin::pin!(fwupd.listen_signals(conn).await.unwrap());
        while let Some(signal) = signals.next().await {
            match signal {
                Signal::Changed => {
                    println!("changed");
                }
                Signal::DeviceAdded(device) => {
                    println!("device added: {:?}", device);
                }
                Signal::DeviceChanged(device) => {
                    println!("device changed: {:?}", device);
                }
                Signal::DeviceRemoved(device) => {
                    println!("device added: {:?}", device);
                }
                Signal::DeviceRequest(request) => {
                    println!("device request: {:?}", request);
                }
                Signal::PropertiesChanged { interface, changed, invalidated } => {
                    println!(
                        "Properties of {} changed:\n changed: {:?}\n invalidated: {:?}",
                        interface, changed, invalidated
                    );
                }
            }
        }
    }
}
