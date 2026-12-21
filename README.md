# rust-alunos

API REST de gestão escolar desenvolvida em **Rust**, oferecendo cadastro e gerenciamento de usuários, turmas, professores, períodos letivos, matérias, alunos e lançamento/consulta de notas com controle de acesso por perfil (`DONO` e `PROFESSOR`).

Equivalente ao sistema feito em Java: java-alunos com o objetivo de testar qual é o melhor programa para fazer backend.

## Tecnologias

- **Linguagem**: Rust (Edition 2024)
- **Framework Web**: [Axum](https://github.com/tokio-rs/axum) 0.8 + Tokio
- **ORM / Banco de Dados**: [Diesel](https://diesel.rs/) 2.4 (`r2d2`, `postgres`, `chrono`, `uuid`, `serde_json`) + PostgreSQL 17
- **Autenticação e Segurança**: Bcrypt (`bcrypt`) para hash de senhas e JWT HS256 (`jsonwebtoken`) armazenado em cookie HTTP-only (`jwt-login`)
- **Validação**: `validator`
- **CORS**: `tower-http`
- **Sistema de geração de código**: Antigravity como Gemini 4 Neon Medium

## Estrutura do Projeto

```text
src/
├── infra/
│   ├── authentication/    # Bcrypt, JWT, cookies HTTP-only e extrator AuthenticatedUser
│   ├── error/             # AppError e mapeamento de respostas HTTP
│   └── utils/             # Variáveis de ambiente, paginação, CORS, AppJson e validadores
├── domain/
│   ├── aluno/             # Alunos, notas por período/matéria e visão geral
│   ├── materia/           # Matérias e associação com turmas e períodos
│   ├── periodo/           # Períodos letivos e associação com turmas
│   ├── professor/         # Professores e contas vinculadas
│   ├── turma/             # Turmas
│   └── user/              # Cadastro, login, logout e /me
│       ├── models/
│       ├── repositories/
│       ├── services/
│       ├── controllers/
│       └── routes.rs
├── db.rs                  # Pool de conexões Diesel/r2d2
├── schema.rs              # Schema gerado pelo Diesel CLI
├── lib.rs                 # Montagem do Router com .merge(...)
└── main.rs                # Ponto de entrada HTTP
migrations/                # Migrações SQL do Diesel
tests/                     # Testes de integração por domínio
```

## Variáveis de Ambiente

Configure um arquivo `.env` na raiz do projeto:

```env
APP_ADDR=0.0.0.0:8000

POSTGRES_USER=root
POSTGRES_PASSWORD=12345678
POSTGRES_DB=alunos
POSTGRES_HOST=postgres
POSTGRES_PORT=5432

DATABASE_URL=postgres://root:12345678@localhost:8000/alunos
JWT_SECRET=kfdg?32ab
```

## Como Executar

### 1. Subir o PostgreSQL com Docker Compose

```bash
docker compose up -d postgres
```

Para subir também a aplicação em modo desenvolvimento com hot reload (`cargo-watch`):

```bash
docker compose up --build
```

### 2. Executar as migrações (Diesel CLI)

```bash
diesel migration run
```

### 3. Executar localmente com Cargo

```bash
cargo run
```

## Autenticação

- Ao realizar `POST /user/create-account` ou `POST /user/login`, a API retorna um cookie HTTP-only chamado `jwt-login` contendo o token JWT assinado com HS256.
- Todas as rotas protegidas exigem esse cookie.
- Usuários criados via `/user/create-account` atuam como **dono** da escola; usuários criados via `/professor/create` atuam como **professor** e têm acesso restrito apenas às turmas, períodos, matérias e alunos vinculados às suas matérias.

## Endpoints da API

### Usuário (`/user`)

| Método   | Rota                   | Descrição                                             |
| -------- | ---------------------- | ----------------------------------------------------- |
| `POST`   | `/user/create-account` | Cria uma nova conta e autentica via cookie            |
| `POST`   | `/user/login`          | Realiza login e define o cookie `jwt-login`           |
| `DELETE` | `/user/deslogin`       | Limpa o cookie de autenticação                        |
| `GET`    | `/user/me`             | Retorna dados do usuário autenticado e se é professor |

### Turma (`/turma`)

| Método | Rota            | Descrição                                                            |
| ------ | --------------- | -------------------------------------------------------------------- |
| `POST` | `/turma/create` | Cria uma nova turma (`SUPERIOR`, `MEDIO`, `FUNDAMENTAL`, `INFANTIL`) |
| `GET`  | `/turma`        | Lista turmas paginadas (`?nome=&pageNumber=0`)                       |
| `GET`  | `/turma/{id}`   | Busca uma turma por ID                                               |
| `PUT`  | `/turma/{id}`   | Atualiza os dados de uma turma                                       |

### Professor (`/professor`)

| Método   | Rota                | Descrição                                                    |
| -------- | ------------------- | ------------------------------------------------------------ |
| `POST`   | `/professor/create` | Cria um professor e sua conta de usuário vinculada           |
| `GET`    | `/professor`        | Lista professores paginados (`?term=&pageNumber=0`)          |
| `GET`    | `/professor/{id}`   | Busca um professor por ID                                    |
| `PUT`    | `/professor/{id}`   | Atualiza os dados de um professor                            |
| `DELETE` | `/professor/{id}`   | Remove um professor (desde que não possua turmas vinculadas) |

### Período (`/periodo`)

| Método   | Rota                                        | Descrição                                                         |
| -------- | ------------------------------------------- | ----------------------------------------------------------------- |
| `POST`   | `/periodo/create`                           | Cria um período (`SEMESTRAL`, `ANUAL`, `TRIMESTRAL`, `BIMESTRAL`) |
| `GET`    | `/periodo`                                  | Lista períodos paginados (`?pageNumber=0`)                        |
| `GET`    | `/periodo/{id}`                             | Busca um período por ID                                           |
| `PUT`    | `/periodo/{id}`                             | Atualiza os dados de um período                                   |
| `DELETE` | `/periodo/{id}`                             | Remove um período e seus vínculos                                 |
| `PATCH`  | `/periodo/add-turma-in-periodo/{periodoId}` | Vincula uma turma ao período (`?turmaId=`)                        |

### Matéria (`/materia`)

| Método   | Rota                                          | Descrição                                                                 |
| -------- | --------------------------------------------- | ------------------------------------------------------------------------- |
| `POST`   | `/materia/create`                             | Cria uma nova matéria                                                     |
| `GET`    | `/materia`                                    | Lista matérias paginadas (`?term=&pageNumber=0`)                          |
| `GET`    | `/materia/{id}`                               | Busca uma matéria por ID                                                  |
| `PUT`    | `/materia/{id}`                               | Atualiza os dados de uma matéria                                          |
| `DELETE` | `/materia/{id}`                               | Remove uma matéria e suas notas/vínculos                                  |
| `PATCH`  | `/materia/change-turma-materia/{materiaId}`   | Altera a turma de uma matéria (`?turmaId=`)                               |
| `PATCH`  | `/materia/add-periodo-in-materia/{materiaId}` | Vincula um período à matéria (`?periodoId=`)                              |
| `GET`    | `/materia/grid-materias/get`                  | Retorna a grade de notas da matéria no período (`?periodoId=&materiaId=`) |
| `GET`    | `/materia/grid-materia/get-periodos`          | Lista os períodos vinculados à matéria (`?idMateria=&pageNumber=0`)       |
| `GET`    | `/materia/materias-of-aluno/{alunoId}`        | Lista as matérias da turma de um aluno (`?pageNumber=0`)                  |

### Aluno (`/aluno`)

| Método   | Rota                        | Descrição                                                     |
| -------- | --------------------------- | ------------------------------------------------------------- |
| `POST`   | `/aluno/create`             | Cadastra um novo aluno em uma turma                           |
| `GET`    | `/aluno`                    | Lista alunos paginados (`?searchTerm=&pageNumber=0`)          |
| `GET`    | `/aluno/{id}`               | Busca um aluno por ID                                         |
| `PUT`    | `/aluno/{id}`               | Atualiza os dados cadastrais de um aluno                      |
| `DELETE` | `/aluno/{id}`               | Remove um aluno e suas notas                                  |
| `PATCH`  | `/aluno/turma/change`       | Transfere um aluno de turma (`?alunoId=&turmaId=`)            |
| `GET`    | `/aluno/overview/{id}`      | Retorna média geral e mapa de notas por matéria/período       |
| `POST`   | `/aluno/nota-aluno/create`  | Cria ou atualiza a nota de um aluno em uma matéria/período    |
| `GET`    | `/aluno/nota-aluno/details` | Consulta detalhes da nota (`?idAluno=&idMateria=&idPeriodo=`) |

## Testes

Certifique-se de que o PostgreSQL configurado em `DATABASE_URL` está em execução e rode:

```bash
cargo test -- --test-threads=1
```

A suíte contém **43 testes de integração** distribuídos entre:

- `tests/aluno_controller_test.rs`
- `tests/materia_controller_test.rs`
- `tests/periodo_controller_test.rs`
- `tests/professor_controller_test.rs`
- `tests/turma_controller_test.rs`
