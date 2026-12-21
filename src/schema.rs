// @generated automatically by Diesel CLI.

diesel::table! {
    aluno (id) {
        id -> Uuid,
        #[max_length = 250]
        nome -> Nullable<Varchar>,
        data_nascimento -> Nullable<Date>,
        #[max_length = 250]
        nome_pai -> Nullable<Varchar>,
        #[max_length = 250]
        nome_mae -> Nullable<Varchar>,
        id_turma -> Nullable<Uuid>,
        dono -> Nullable<Uuid>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    materia (id) {
        id -> Uuid,
        #[max_length = 250]
        nome -> Nullable<Varchar>,
        professor -> Nullable<Uuid>,
        turma -> Nullable<Uuid>,
        dono -> Nullable<Uuid>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    nota_aluno_periodo_materia (aluno_id, periodo_id, materia_id) {
        nota -> Nullable<Float8>,
        aluno_id -> Uuid,
        periodo_id -> Uuid,
        materia_id -> Uuid,
        details -> Nullable<Jsonb>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    periodo (id) {
        id -> Uuid,
        #[max_length = 30]
        tipo -> Nullable<Varchar>,
        inicio -> Nullable<Date>,
        fim -> Nullable<Date>,
        dono -> Nullable<Uuid>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    periodo_materia (materia_id, periodo_id) {
        materia_id -> Uuid,
        periodo_id -> Uuid,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    professor (id) {
        id -> Uuid,
        dono -> Uuid,
        user_related -> Nullable<Uuid>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    turma (id) {
        id -> Uuid,
        #[max_length = 250]
        nome -> Nullable<Varchar>,
        #[max_length = 20]
        tipo -> Nullable<Varchar>,
        tamanho_maximo -> Nullable<Int8>,
        dono -> Nullable<Uuid>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    turma_periodo (turma_id, periodo_id) {
        turma_id -> Uuid,
        periodo_id -> Uuid,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        #[max_length = 100]
        email -> Varchar,
        senha -> Text,
        data_nascimento -> Nullable<Date>,
        #[max_length = 100]
        nome -> Nullable<Varchar>,
        #[max_length = 100]
        sobrenome -> Nullable<Varchar>,
        created_at -> Nullable<Timestamptz>,
        updated_at -> Nullable<Timestamptz>,
        is_deleted -> Nullable<Bool>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::joinable!(aluno -> turma (id_turma));
diesel::joinable!(aluno -> users (dono));
diesel::joinable!(materia -> professor (professor));
diesel::joinable!(materia -> turma (turma));
diesel::joinable!(materia -> users (dono));
diesel::joinable!(nota_aluno_periodo_materia -> aluno (aluno_id));
diesel::joinable!(nota_aluno_periodo_materia -> materia (materia_id));
diesel::joinable!(nota_aluno_periodo_materia -> periodo (periodo_id));
diesel::joinable!(periodo -> users (dono));
diesel::joinable!(periodo_materia -> materia (materia_id));
diesel::joinable!(periodo_materia -> periodo (periodo_id));
diesel::joinable!(turma -> users (dono));
diesel::joinable!(turma_periodo -> periodo (periodo_id));
diesel::joinable!(turma_periodo -> turma (turma_id));

diesel::allow_tables_to_appear_in_same_query!(
    aluno,
    materia,
    nota_aluno_periodo_materia,
    periodo,
    periodo_materia,
    professor,
    turma,
    turma_periodo,
    users,
);
