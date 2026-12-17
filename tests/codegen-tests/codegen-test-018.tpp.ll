; ModuleID = 'codegen-test-018.tpp'
source_filename = "codegen-test-018.tpp"

@n.1 = global i32 0
@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @fatorial.2(i32 %0) {
entry:
  %fat.4 = alloca i32, align 4
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  %var.load = load i32, ptr %n.addr, align 4
  %icmp = icmp sgt i32 %var.load, 0
  br i1 %icmp, label %if.then, label %if.else

if.then:                                          ; preds = %entry
  store i32 1, ptr %fat.4, align 4
  br label %repeat.body

if.else:                                          ; preds = %entry
  ret i32 0

repeat.body:                                      ; preds = %repeat.condition, %if.then
  %var.load1 = load i32, ptr %fat.4, align 4
  %var.load2 = load i32, ptr %n.addr, align 4
  %mul = mul i32 %var.load1, %var.load2
  store i32 %mul, ptr %fat.4, align 4
  %var.load3 = load i32, ptr %n.addr, align 4
  %sub = sub i32 %var.load3, 1
  store i32 %sub, ptr %n.addr, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load4 = load i32, ptr %n.addr, align 4
  %icmp5 = icmp eq i32 %var.load4, 0
  br i1 %icmp5, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load6 = load i32, ptr %fat.4, align 4
  ret i32 %var.load6
}

define i32 @main() {
entry:
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr @n.1)
  %var.load = load i32, ptr @n.1, align 4
  %call = call i32 @fatorial.2(i32 %var.load)
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %call)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
