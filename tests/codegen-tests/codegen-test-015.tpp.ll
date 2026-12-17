; ModuleID = 'codegen-test-015.tpp'
source_filename = "codegen-test-015.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @soma.1(i32 %0, i32 %1) {
entry:
  %x.addr = alloca i32, align 4
  store i32 %0, ptr %x.addr, align 4
  %y.addr = alloca i32, align 4
  store i32 %1, ptr %y.addr, align 4
  %var.load = load i32, ptr %x.addr, align 4
  %var.load1 = load i32, ptr %y.addr, align 4
  %add = add i32 %var.load, %var.load1
  ret i32 %add
}

define i32 @sub.4(i32 %0, i32 %1) {
entry:
  %z.addr = alloca i32, align 4
  store i32 %0, ptr %z.addr, align 4
  %t.addr = alloca i32, align 4
  store i32 %1, ptr %t.addr, align 4
  %var.load = load i32, ptr %z.addr, align 4
  %var.load1 = load i32, ptr %t.addr, align 4
  %sub = sub i32 %var.load, %var.load1
  ret i32 %sub
}

define i32 @main() {
entry:
  %i.11 = alloca i32, align 4
  %c.10 = alloca i32, align 4
  %b.9 = alloca i32, align 4
  %a.8 = alloca i32, align 4
  store i32 0, ptr %i.11, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %a.8)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %b.9)
  %var.load = load i32, ptr %a.8, align 4
  %var.load2 = load i32, ptr %b.9, align 4
  %call = call i32 @soma.1(i32 %var.load, i32 %var.load2)
  %var.load3 = load i32, ptr %a.8, align 4
  %var.load4 = load i32, ptr %b.9, align 4
  %call5 = call i32 @sub.4(i32 %var.load3, i32 %var.load4)
  %call6 = call i32 @soma.1(i32 %call, i32 %call5)
  store i32 %call6, ptr %c.10, align 4
  %var.load7 = load i32, ptr %c.10, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load7)
  %var.load8 = load i32, ptr %i.11, align 4
  %add = add i32 %var.load8, 1
  store i32 %add, ptr %i.11, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load9 = load i32, ptr %i.11, align 4
  %icmp = icmp eq i32 %var.load9, 5
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
