; ModuleID = 'codegen-test-004.tpp'
source_filename = "codegen-test-004.tpp"

@a.1 = global i32 0
@b.2 = global i32 0

define i32 @main() {
entry:
  %c.4 = alloca i32, align 4
  store i32 10, ptr @a.1, align 4
  store i32 20, ptr @b.2, align 4
  %var.load = load i32, ptr @a.1, align 4
  %var.load1 = load i32, ptr @b.2, align 4
  %add = add i32 %var.load, %var.load1
  store i32 %add, ptr %c.4, align 4
  %var.load2 = load i32, ptr %c.4, align 4
  ret i32 %var.load2
}
