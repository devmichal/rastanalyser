

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // tonic_build::configure()          // konfiguracja generowania
    //     .build_server(true)           // generuj serwer gRPC
    //     .build_client(true)           // generuj klienta gRPC
    //     .compile(
    //         &["src/api/file.proto"],  // lista plików .proto
    //         &["src/api"],             // katalogi include
    //     )?;
    // Ok(())

    tonic_build::compile_protos("src/api/file.proto")?;
    Ok(())
}