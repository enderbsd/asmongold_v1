//! The running server (`ASMONGOLD_SERVER`, else `protocol::LOCAL_SERVER`) plays whole games.

#[test]
#[ignore = "needs a running server: make check-servers"]
fn the_server_plays() {
    let address =
        std::env::var("ASMONGOLD_SERVER").unwrap_or_else(|_| protocol::LOCAL_SERVER.to_owned());
    support::plays_two_games(&address);
}
