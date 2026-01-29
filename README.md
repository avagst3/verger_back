# Verger Backend

Data base backend for sync verger mobile app user data.

# Requirement

Rustc > 1.92
Cargo > 1.92

Diesel CLI (follow : [text](https://diesel.rs/guides/getting-started) to install it)

# Get started

Be sure to have the following .env file :

``` .env
DATABASE_URL=postgres:postgres://username:password@localhost/bdname
CLIENT_ID="your-google-oauth-id"
```


Then run the project :

```
cargo run
```