
#[macro_export]
macro_rules! insert_new {
    ($table:path, $model:ident, $new:expr, $conn:expr) => {
        diesel::insert_into($table)
            .values(&$new)
            .returning($model::as_returning())
            .get_result($conn)
    };
}


#[macro_export]
macro_rules! select_all {
    ($table:path,$model:ident,$conn:expr) => {
        $table
            .select($model::as_select())
            .load($conn)
    };
}

#[macro_export]
macro_rules! select_with_filer {
    ($table:path,$filter:expr,$model:ident,$conn:expr) => {
        $table
            .filter($filter)
            .select($model::as_select())
            .load($conn)
    };
}

#[macro_export]
macro_rules! select_all_jointure {
    ($join_expr:expr, $filter:expr, $selection:expr, $model:path, $conn:expr) => {
        $join_expr
            .filter($filter)
            .select($selection)
            .load::<$model>($conn)
            .ok()
    };
}


#[macro_export]
macro_rules! delete {
    ($item:expr,$conn:expr) => {
        diesel::delete($item)
            .execute($conn)
    };
}

#[macro_export]
macro_rules! update {
    ($target:path,$id:expr,$update:expr,$model:ident,$conn:expr) => {
        diesel::update($target.find($id))
            .set($update)
            .returning($model::as_returning())
            .get_result($conn)
    };
}