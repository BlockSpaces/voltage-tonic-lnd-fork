// List wallet accounts (xpubs) from an LND node via WalletKit gRPC.
//
// Usage:
//   cargo run --features=walletrpc --example list_accounts \
//     https://host:10009 /path/to/tls.pem <hex-admin-macaroon>
use voltage_tonic_lnd::Client;

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let address = args
        .next()
        .expect("usage: list_accounts <https://host:10009> <tls.pem> <hex-macaroon>");
    let cert_path = args.next().expect("missing tls.pem path");
    let macaroon = args.next().expect("missing hex macaroon");

    let mut client = Client::builder()
        .address(address)
        .cert_path(cert_path)
        .macaroon_contents(macaroon)
        .build()
        .await
        .expect("connect");

    let resp = client
        .wallet()
        .list_accounts(voltage_tonic_lnd::walletrpc::ListAccountsRequest {
            name: String::new(),
            address_type: voltage_tonic_lnd::walletrpc::AddressType::Unknown as i32,
        })
        .await
        .expect("list_accounts");

    for acc in resp.into_inner().accounts {
        println!(
            "{}|{}|{}|{}",
            acc.name,
            acc.derivation_path,
            acc.extended_public_key,
            acc.address_type
        );
    }
}
