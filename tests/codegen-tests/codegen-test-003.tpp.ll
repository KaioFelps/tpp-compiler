; ModuleID = 'codegen-test-003.tpp'
source_filename = "codegen-test-003.tpp"

@a.1 = global i32 0

define i32 @main() {
entry:
  %b.3 = alloca i32, align 4
  store i32 10, ptr @a.1, align 4
  %var.load = load i32, ptr @a.1, align 4
  store i32 %var.load, ptr %b.3, align 4
  %var.load1 = load i32, ptr %b.3, align 4
  ret i32 %var.load1
}
