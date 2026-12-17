; ModuleID = 'codegen-test-034.tpp'
source_filename = "codegen-test-034.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %i.4 = alloca i32, align 4
  %b.3 = alloca i32, align 4
  %a.2 = alloca i32, align 4
  store i32 0, ptr %a.2, align 4
  store i32 1, ptr %b.3, align 4
  store i32 0, ptr %i.4, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %b.3, align 4
  %var.load1 = load i32, ptr %a.2, align 4
  %var.load2 = load i32, ptr %b.3, align 4
  %add = add i32 %var.load1, %var.load2
  store i32 %var.load, ptr %a.2, align 4
  store i32 %add, ptr %b.3, align 4
  %var.load3 = load i32, ptr %i.4, align 4
  %add4 = add i32 %var.load3, 1
  store i32 %add4, ptr %i.4, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load5 = load i32, ptr %i.4, align 4
  %icmp = icmp eq i32 %var.load5, 6
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load6 = load i32, ptr %a.2, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load6)
  %var.load7 = load i32, ptr %b.3, align 4
  %printf8 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load7)
  ret i32 0
}

declare i32 @printf(ptr, ...)
