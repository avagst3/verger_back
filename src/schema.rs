// @generated automatically by Diesel CLI.

diesel::table! {
    comments (id) {
        id -> Uuid,
        treeid -> Uuid,
        data -> Varchar,
        user_id -> Uuid,
    }
}

diesel::table! {
    fruits (id) {
        id -> Uuid,
        name -> Varchar,
        description -> Varchar,
        timeripe -> Varchar,
        timeplant -> Varchar,
        #[sql_name = "type"]
        type_ -> Varchar,
        illustrationpath -> Nullable<Varchar>,
        user_id -> Uuid,
    }
}

diesel::table! {
    identities (id) {
        id -> Uuid,
        user_id -> Uuid,
        provider -> Varchar,
        provider_id -> Varchar,
        password_hash -> Nullable<Varchar>,
    }
}

diesel::table! {
    orchards (id) {
        id -> Uuid,
        user_id -> Uuid,
        name -> Varchar,
        location -> Varchar,
        illustrationpath -> Nullable<Varchar>,
        mappath -> Nullable<Varchar>,
    }
}

diesel::table! {
    trees (id) {
        id -> Uuid,
        orchardid -> Uuid,
        fruitid -> Nullable<Uuid>,
        name -> Varchar,
        row -> Varchar,
        column -> Varchar,
        dateplant -> Int4,
        user_id -> Uuid,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        email -> Varchar,
        display_name -> Nullable<Varchar>,
        created_at -> Timestamp,
    }
}

diesel::joinable!(comments -> trees (treeid));
diesel::joinable!(comments -> users (user_id));
diesel::joinable!(fruits -> users (user_id));
diesel::joinable!(identities -> users (user_id));
diesel::joinable!(orchards -> users (user_id));
diesel::joinable!(trees -> fruits (fruitid));
diesel::joinable!(trees -> orchards (orchardid));
diesel::joinable!(trees -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(comments, fruits, identities, orchards, trees, users,);
