//! A sign-in client in the app's own data folder is found there, without an environment
//! variable: the front end sets that folder with `paths::set` before anything opens (on
//! Windows `%APPDATA%\Sudomail`), and `oauth.env` in it is read. This is the path the app
//! uses for `SUDOMAIL_MICROSOFT_CLIENT_ID` and the Google pair.

#[test]
fn a_client_in_the_data_folders_oauth_env_is_read() {
    let dir = std::env::temp_dir().join(format!("sudomail-signin-{}", std::process::id()));
    let cache = dir.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(
        dir.join("oauth.env"),
        "# registered in Microsoft Entra\n\
         SUDOMAIL_MICROSOFT_CLIENT_ID=\"11111111-2222-3333-4444-555555555555\"\n",
    )
    .unwrap();
    sudomail_core::paths::set(&dir, &cache).unwrap();
    // The environment would win over the file, and this binary has one test: take it out so
    // the file is what is read.
    // SAFETY: no other thread of this test binary reads the environment.
    unsafe { std::env::remove_var("SUDOMAIL_MICROSOFT_CLIENT_ID") };
    let config = sudomail_core::microsoft::Config::load().expect("a client from oauth.env");
    assert!(!config.is_placeholder());
    std::fs::remove_dir_all(&dir).ok();
}
