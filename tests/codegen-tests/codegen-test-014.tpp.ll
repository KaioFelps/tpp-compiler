; ModuleID = 'codegen-test-014.tpp'
source_filename = "codegen-test-014.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @soma.1(i32 %0, i32 %1) {
entry:
  %a.addr = alloca i32, align 4
  store i32 %0, ptr %a.addr, align 4
  %b.addr = alloca i32, align 4
  store i32 %1, ptr %b.addr, align 4
  %var.load = load i32, ptr %a.addr, align 4
  %var.load1 = load i32, ptr %b.addr, align 4
  %add = add i32 %var.load, %var.load1
  ret i32 %add
}

define i32 @main() {
entry:
  %i.8 = alloca i32, align 4
  %c.7 = alloca i32, align 4
  %b.6 = alloca i32, align 4
  %a.5 = alloca i32, align 4
  store i32 0, ptr %i.8, align 4
  store i32 0, ptr %c.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %a.5)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %b.6)
  %var.load = load i32, ptr %a.5, align 4
  %var.load2 = load i32, ptr %b.6, align 4
  %icmp = icmp ne i32 %var.load, %var.load2
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body
  %var.load3 = load i32, ptr %a.5, align 4
  %var.load4 = load i32, ptr %b.6, align 4
  %call = call i32 @soma.1(i32 %var.load3, i32 %var.load4)
  store i32 %call, ptr %c.7, align 4
  %var.load5 = load i32, ptr %c.7, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load5)
  br label %if.end

if.end:                                           ; preds = %if.then, %repeat.body
  %var.load6 = load i32, ptr %i.8, align 4
  %add = add i32 %var.load6, 1
  store i32 %add, ptr %i.8, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %if.end
  %var.load7 = load i32, ptr %i.8, align 4
  %icmp8 = icmp eq i32 %var.load7, 5
  br i1 %icmp8, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
