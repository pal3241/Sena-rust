//! Real Minecraft server integration test for Gate G verification.

use std::sync::Arc;
use std::time::Duration;

use sena_client::AzaleaClientAdapter;
use sena_core::{ClientConfig, ConnectionState, MinecraftClientAdapter};

#[tokio::test]
#[ignore = "requires running Minecraft server on localhost:25565"]
async fn gate_g_real_server_connection() {
    // This test requires a real Minecraft server running on localhost:25565
    // Start with: java -Xms512M -Xmx1G -jar server.jar nogui
    // And set online-mode=false in server.properties

    let adapter = AzaleaClientAdapter::new();
    let config = ClientConfig {
        server_address: "localhost:25565".to_string(),
        username: "SenaTestBot".to_string(),
        ..Default::default()
    };

    // Connect to the real server
    let result = tokio::time::timeout(Duration::from_secs(60), adapter.connect(&config)).await;

    match result {
        Ok(Ok(info)) => {
            println!("Connected successfully: {:?}", info);
            assert!(info.username == "SenaTestBot");
            assert!(adapter.connection_state() == ConnectionState::Ready);

            // Test observation
            let obs = adapter.observe().await;
            println!("Observation: {:?}", obs);
            assert!(obs.is_ok(), "Observation should succeed when connected");

            // Test a simple command
            let cmd_result = adapter
                .execute(sena_core::ClientCommand::Chat {
                    message: "Hello from Sena!".to_string(),
                })
                .await;
            println!("Chat command result: {:?}", cmd_result);
            assert!(cmd_result.is_ok(), "Chat command should succeed");

            // Disconnect
            let disconnect_result = adapter.disconnect().await;
            assert!(disconnect_result.is_ok(), "Disconnect should succeed");
            assert!(adapter.connection_state() == ConnectionState::Disconnected);
        }
        Ok(Err(e)) => {
            panic!("Connection failed: {:?}", e);
        }
        Err(_) => {
            panic!(
                "Connection timed out after 60 seconds - is the server running on localhost:25565?"
            );
        }
    }
}
