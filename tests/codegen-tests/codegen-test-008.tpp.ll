; ModuleID = 'codegen-test-008.tpp'
source_filename = "codegen-test-008.tpp"

@n.1 = global i32 0
@soma.2 = global i32 0

define i32 @main() {
entry:
  store i32 10, ptr @n.1, align 4
  store i32 0, ptr @soma.2, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr @soma.2, align 4
  %var.load1 = load i32, ptr @n.1, align 4
  %add = add i32 %var.load, %var.load1
  store i32 %add, ptr @soma.2, align 4
  %var.load2 = load i32, ptr @n.1, align 4
  %sub = sub i32 %var.load2, 1
  store i32 %sub, ptr @n.1, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load3 = load i32, ptr @n.1, align 4
  %icmp = icmp eq i32 %var.load3, 0
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load4 = load i32, ptr @soma.2, align 4
  ret i32 %var.load4
}
