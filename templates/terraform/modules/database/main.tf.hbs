resource "aws_db_subnet_group" "main" {
  name       = "${var.project_name}-${var.environment}-db-subnet"
  subnet_ids = var.subnet_ids
  tags       = { Name = "${var.project_name}-${var.environment}-db-subnet" }
}

resource "aws_security_group" "db" {
  name_prefix = "${var.project_name}-${var.environment}-db-"
  vpc_id      = var.vpc_id

  ingress {
    from_port       = local.db_port
    to_port         = local.db_port
    protocol        = "tcp"
    security_groups = var.allowed_sg_ids
  }

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }

  lifecycle { create_before_destroy = true }
}

resource "random_password" "db_password" {
  length  = 32
  special = false
}

resource "aws_secretsmanager_secret" "db_password" {
  name = "${var.project_name}-${var.environment}-db-password"
}

resource "aws_secretsmanager_secret_version" "db_password" {
  secret_id     = aws_secretsmanager_secret.db_password.id
  secret_string = random_password.db_password.result
}

resource "aws_db_instance" "main" {
  identifier = "${var.project_name}-${var.environment}"
  engine         = local.rds_engine
  engine_version = local.rds_engine_version
  instance_class = var.db_instance_class
  db_name  = replace(var.db_name, "-", "_")
  username = var.db_username
  password = random_password.db_password.result
  db_subnet_group_name   = aws_db_subnet_group.main.name
  vpc_security_group_ids = [aws_security_group.db.id]
  allocated_storage     = 20
  max_allocated_storage = 100
  storage_encrypted     = true
  multi_az            = var.environment == "production"
  skip_final_snapshot = var.environment != "production"
  backup_retention_period = var.environment == "production" ? 7 : 1
  deletion_protection     = var.environment == "production"
}

locals {
  rds_engine         = var.db_engine == "mysql" ? "mysql" : "postgres"
  rds_engine_version = var.db_engine == "mysql" ? "8.0" : "16"
  db_port            = var.db_engine == "mysql" ? 3306 : 5432
}

variable "project_name" { type = string }
variable "environment" { type = string }
variable "db_engine" { type = string }
variable "db_instance_class" { type = string }
variable "db_name" { type = string }
variable "db_username" { type = string }
variable "vpc_id" { type = string }
variable "subnet_ids" { type = list(string) }
variable "allowed_sg_ids" { type = list(string) }

output "endpoint" { value = aws_db_instance.main.endpoint }
output "connection_url" {
  value     = "${local.rds_engine}://${var.db_username}:${random_password.db_password.result}@${aws_db_instance.main.endpoint}/${replace(var.db_name, "-", "_")}"
  sensitive = true
}
