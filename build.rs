use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed=LND_REPO_DIR");
    let lnd_dir = match std::env::var_os("LND_REPO_DIR") {
        Some(lnd_repo_path) => PathBuf::from(lnd_repo_path).join("lnrpc"),
        None => PathBuf::from("vendor"),
    };

    let proto_file = lnd_dir.join("lightning.proto");
    println!("cargo:rerun-if-changed={}", proto_file.display());

    let protos = [
        "chainrpc/chainkit.proto",
        "chainrpc/chainnotifier.proto",
        "invoicesrpc/invoices.proto",
        "lightning.proto",
        "peersrpc/peers.proto",
        "routerrpc/router.proto",
        "signrpc/signer.proto",
        "stateservice.proto",
        "verrpc/verrpc.proto",
        "walletrpc/walletkit.proto",
        "walletunlocker.proto",
    ];

    let lnd_proto_paths: Vec<_> = protos.iter().map(|proto| lnd_dir.join(proto)).collect();

    println!("cargo:rerun-if-env-changed=TAPROOT_ASSETS_REPO_DIR");
    let tap_dir = match std::env::var_os("TAPROOT_ASSETS_REPO_DIR") {
        Some(taproot_assets_repo_path) => PathBuf::from(taproot_assets_repo_path).join("taprpc"),
        None => PathBuf::from("vendor"),
    };

    let proto_file = tap_dir.join("taprootassets.proto");
    println!("cargo:rerun-if-changed={}", proto_file.display());

    let protos = [
        "assetwalletrpc/assetwallet.proto",
        "mintrpc/mint.proto",
        "priceoraclerpc/price_oracle.proto",
        "rfqrpc/rfq.proto",
        "tapchannelrpc/tapchannel.proto",
        "tapdevrpc/tapdev.proto",
        "taprootassets.proto",
        "universerpc/universe.proto",
    ];

    let tap_proto_paths: Vec<_> = protos.iter().map(|proto| tap_dir.join(proto)).collect();

    tonic_prost_build::configure()
        .build_client(true)
        .build_server(false)
        // WalletUnlocker / WatchOnly (BlockSpaces patch A)
        .type_attribute("GenSeedResponse", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("UnlockWalletRequest", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("UnlockWalletResponse", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("InitWalletRequest", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("WatchOnly", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("WatchOnlyAccount", "#[derive(serde::Deserialize, serde::Serialize)]")
        // Additional useful serde derives from main
        .type_attribute("ChanBackupSnapshot", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("MultiChanBackup", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("ChannelBackups", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("ChannelBackup", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("ChannelPoint", "#[derive(serde::Deserialize, serde::Serialize)]")
        .type_attribute("funding_txid", "#[derive(serde::Deserialize, serde::Serialize)]")
        .compile_protos(
            &lnd_proto_paths.into_iter().chain(tap_proto_paths).collect::<Vec<_>>(),
            &[lnd_dir, tap_dir],
        )?;
    Ok(())
}
