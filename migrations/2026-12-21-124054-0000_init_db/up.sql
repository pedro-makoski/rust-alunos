-- Your SQL goes here
CREATE TABLE users (
    id uuid NOT NULL,
    email varchar(100) UNIQUE NOT NULL,
    senha text NOT NULL,
    data_nascimento date,
    nome varchar(100),
    sobrenome varchar(100),

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id)
);

CREATE TABLE turma (
    id uuid NOT NULL,
    nome varchar(250),
    tipo varchar(20),
    tamanho_maximo bigint,
    dono uuid,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id),
    CONSTRAINT chk_tipo CHECK (tipo IN ('SUPERIOR', 'MEDIO', 'FUNDAMENTAL', 'INFANTIL')),
    CONSTRAINT dono_turma FOREIGN KEY (dono) REFERENCES users(id)
);

CREATE TABLE aluno (
    id uuid NOT NULL,
    nome varchar(250),
    data_nascimento date,
    nome_pai varchar(250),
    nome_mae varchar(250),
    id_turma uuid,
    dono uuid,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id),
    CONSTRAINT fork_aluno_turma FOREIGN KEY (id_turma) REFERENCES turma(id),
    CONSTRAINT dono_aluno FOREIGN KEY (dono) REFERENCES users(id)
);

CREATE TABLE periodo (
    id uuid NOT NULL,
    tipo varchar(30),
    inicio date,
    fim date,
    dono uuid,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id),
    CONSTRAINT check_tipo_periodo CHECK (tipo IN ('SEMESTRAL', 'ANUAL', 'TRIMESTRAL', 'BIMESTRAL')),
    CONSTRAINT dono_periodo FOREIGN KEY (dono) REFERENCES users(id)
);

CREATE TABLE turma_periodo (
    turma_id uuid NOT NULL,
    periodo_id uuid NOT NULL,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (turma_id, periodo_id),
    CONSTRAINT turma_periodo_ids_turma FOREIGN KEY (turma_id) REFERENCES turma(id),
    CONSTRAINT turma_periodo_ids_periodo FOREIGN KEY (periodo_id) REFERENCES periodo(id)
);

CREATE TABLE professor (
    id uuid NOT NULL,
    dono uuid NOT NULL,
    user_related uuid,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id),
    CONSTRAINT dono_professor FOREIGN KEY (dono) REFERENCES users(id),
    CONSTRAINT user_teacher_id FOREIGN KEY (user_related) REFERENCES users(id)
);

CREATE TABLE materia (
    id uuid NOT NULL,
    nome varchar(250),
    professor uuid,
    turma uuid,
    dono uuid,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (id),
    CONSTRAINT professor_materia FOREIGN KEY (professor) REFERENCES professor(id),
    CONSTRAINT turma_materia FOREIGN KEY (turma) REFERENCES turma(id),
    CONSTRAINT dono_materia FOREIGN KEY (dono) REFERENCES users(id)
);

CREATE TABLE periodo_materia (
    materia_id uuid NOT NULL,
    periodo_id uuid NOT NULL,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (materia_id, periodo_id),
    CONSTRAINT periodo_materia_periodo FOREIGN KEY (periodo_id) REFERENCES periodo(id),
    CONSTRAINT periodo_materia_materia FOREIGN KEY (materia_id) REFERENCES materia(id)
);

CREATE TABLE nota_aluno_periodo_materia (
    nota double precision,
    aluno_id uuid NOT NULL,
    periodo_id uuid NOT NULL,
    materia_id uuid NOT NULL,
    details jsonb,

    created_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE,
    is_deleted boolean,
    deleted_at TIMESTAMP WITH TIME ZONE,

    PRIMARY KEY (aluno_id, periodo_id, materia_id),
    CONSTRAINT nota_aluno FOREIGN KEY (aluno_id) REFERENCES aluno(id),
    CONSTRAINT nota_periodo FOREIGN KEY (periodo_id) REFERENCES periodo(id),
    CONSTRAINT nota_materia FOREIGN KEY (materia_id) REFERENCES materia(id)
);

CREATE INDEX id_user ON users (id);
CREATE INDEX id_turma ON turma (id);
CREATE INDEX dono_turma ON turma (dono);
CREATE INDEX id_aluno ON aluno (id);
CREATE INDEX dono_aluno ON aluno (dono);
CREATE INDEX periodo_id ON periodo (id);
CREATE INDEX dono_periodo ON periodo (dono);
CREATE INDEX turma_periodo_index ON turma_periodo (turma_id, periodo_id);
CREATE INDEX professor_id ON professor (id);
CREATE INDEX professor_dono ON professor (dono);
CREATE INDEX materia_id ON materia (id);
CREATE INDEX materia_dono ON materia (dono);
CREATE INDEX periodo_materia_index ON periodo_materia (periodo_id, materia_id);
CREATE INDEX nota_index ON nota_aluno_periodo_materia (aluno_id, periodo_id, materia_id);