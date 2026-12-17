; ModuleID = 'codegen-test-022.tpp'
source_filename = "codegen-test-022.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @maiorde2.1(i32 %0, i32 %1) {
entry:
  %x.addr = alloca i32, align 4
  store i32 %0, ptr %x.addr, align 4
  %y.addr = alloca i32, align 4
  store i32 %1, ptr %y.addr, align 4
  %var.load = load i32, ptr %x.addr, align 4
  %var.load1 = load i32, ptr %y.addr, align 4
  %icmp = icmp sgt i32 %var.load, %var.load1
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %entry
  %var.load2 = load i32, ptr %x.addr, align 4
  ret i32 %var.load2

if.end:                                           ; preds = %entry
  %var.load3 = load i32, ptr %y.addr, align 4
  ret i32 %var.load3
}

define i32 @maiorde4.4(i32 %0, i32 %1, i32 %2, i32 %3) {
entry:
  %a.addr = alloca i32, align 4
  store i32 %0, ptr %a.addr, align 4
  %b.addr = alloca i32, align 4
  store i32 %1, ptr %b.addr, align 4
  %c.addr = alloca i32, align 4
  store i32 %2, ptr %c.addr, align 4
  %d.addr = alloca i32, align 4
  store i32 %3, ptr %d.addr, align 4
  %var.load = load i32, ptr %a.addr, align 4
  %var.load1 = load i32, ptr %b.addr, align 4
  %call = call i32 @maiorde2.1(i32 %var.load, i32 %var.load1)
  %var.load2 = load i32, ptr %c.addr, align 4
  %var.load3 = load i32, ptr %d.addr, align 4
  %call4 = call i32 @maiorde2.1(i32 %var.load2, i32 %var.load3)
  %call5 = call i32 @maiorde2.1(i32 %call, i32 %call4)
  ret i32 %call5
}

define i32 @main() {
entry:
  %D.13 = alloca i32, align 4
  %C.12 = alloca i32, align 4
  %B.11 = alloca i32, align 4
  %A.10 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %A.10)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %B.11)
  %scanf2 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %C.12)
  %scanf3 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %D.13)
  %var.load = load i32, ptr %A.10, align 4
  %var.load4 = load i32, ptr %B.11, align 4
  %var.load5 = load i32, ptr %C.12, align 4
  %var.load6 = load i32, ptr %D.13, align 4
  %call = call i32 @maiorde4.4(i32 %var.load, i32 %var.load4, i32 %var.load5, i32 %var.load6)
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %call)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
