use std::{fs, path::PathBuf, error::Error, fmt};
use eve_esi;
use eve_esi::oauth2::token;
use oauth2::TokenResponse;


mod config;

#[tokio::main]
async fn main() {
    let config_path = PathBuf::from(r"C:\Users\wario\Documents\GitHub\logi-leaderboard\config.toml");
    let config:config::Config = config::read_config(config_path);
    println!("{:?}", config);

    let esi_client = eve_esi::Client::builder()
        .user_agent(&config.esi_settings.user_agent)
        .client_id(&config.esi_settings.client_id)
        .client_secret(&config.esi_settings.client_secret)
        .callback_url(&config.esi_settings.callback_url)
        .build()
        .expect("Failed to build Client");


    // Build the scopes we wish to request from the user
    let scopes = eve_esi::ScopeBuilder::new().contracts(eve_esi::scope::contracts::ContractsScopes::new().read_corporation_contracts()).build();

    // Generate the login url or return an error if one occurs
    let login_url = match esi_client.oauth2().login_url(scopes) {
        Ok(login_url) => login_url,
        // If OAuth2 is not properly configured for the ESI client then an error will be returned
        Err(err) => {
            println!("Error initiating OAuth login: {}", err);
            std::process::exit(1);            
        }
    };
    println!("{:?}", &login_url.login_url);

    let token_result = esi_client.oauth2().get_token(&config.esi_settings.auth_code).await;

    match token_result {
        Ok(token_data) => {
            // 3. Use the getter method () to get the string
            let access_token = token_data.access_token();
            println!("Successfully retrieved token: {}", access_token.secret().to_string());
        }
        Err(e) => {
            eprintln!("Failed to get token from ESI: {:?}", e);
        }
    }

    // match token  {
    //     Ok(token ) => {
    //         println!("Access Token: {}", token.)
    //     }
    //     Err(e) => {
    //         eprintln!("Failed to get token: {}", e);
    //     }
    // }

    // let access_token = token.access_token();

    // let refresh_token = token.refresh_token().expect("Expected refresh token, found None");

    let corporation = esi_client.corporation().get_corporation_information(config.global_settings.corporation_id).await.unwrap();
    println!("Corporation name: {}", corporation.name);


}
