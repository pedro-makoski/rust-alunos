-- This file should undo anything in `up.sql`
DROP INDEX IF EXISTS nota_index;
DROP INDEX IF EXISTS periodo_materia_index;
DROP INDEX IF EXISTS materia_dono;
DROP INDEX IF EXISTS materia_id;
DROP INDEX IF EXISTS professor_dono;
DROP INDEX IF EXISTS professor_id;
DROP INDEX IF EXISTS turma_periodo_index;
DROP INDEX IF EXISTS dono_periodo;
DROP INDEX IF EXISTS periodo_id;
DROP INDEX IF EXISTS dono_aluno;
DROP INDEX IF EXISTS id_aluno;
DROP INDEX IF EXISTS dono_turma;
DROP INDEX IF EXISTS id_turma;
DROP INDEX IF EXISTS id_user;

DROP TABLE IF EXISTS nota_aluno_periodo_materia;
DROP TABLE IF EXISTS periodo_materia;
DROP TABLE IF EXISTS materia;
DROP TABLE IF EXISTS professor;
DROP TABLE IF EXISTS turma_periodo;
DROP TABLE IF EXISTS periodo;
DROP TABLE IF EXISTS aluno;
DROP TABLE IF EXISTS turma;
DROP TABLE IF EXISTS users;