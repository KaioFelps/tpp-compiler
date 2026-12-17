; ModuleID = 'codegen-test-023.tpp'
source_filename = "codegen-test-023.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @fibonacciRec.1(i32 %0) {
entry:
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  %var.load = load i32, ptr %n.addr, align 4
  %icmp = icmp sle i32 %var.load, 1
  br i1 %icmp, label %if.then, label %if.else

if.then:                                          ; preds = %entry
  %var.load1 = load i32, ptr %n.addr, align 4
  ret i32 %var.load1

if.else:                                          ; preds = %entry
  %var.load2 = load i32, ptr %n.addr, align 4
  %sub = sub i32 %var.load2, 1
  %call = call i32 @fibonacciRec.1(i32 %sub)
  %var.load3 = load i32, ptr %n.addr, align 4
  %sub4 = sub i32 %var.load3, 2
  %call5 = call i32 @fibonacciRec.1(i32 %sub4)
  %add = add i32 %call, %call5
  ret i32 %add
}

define i32 @fibonacciIter.3(i32 %0) {
entry:
  %k.7 = alloca i32, align 4
  %f.6 = alloca i32, align 4
  %i.5 = alloca i32, align 4
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  store i32 1, ptr %i.5, align 4
  store i32 0, ptr %f.6, align 4
  store i32 1, ptr %k.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.5, align 4
  %var.load1 = load i32, ptr %f.6, align 4
  %add = add i32 %var.load, %var.load1
  store i32 %add, ptr %f.6, align 4
  %var.load2 = load i32, ptr %f.6, align 4
  %var.load3 = load i32, ptr %i.5, align 4
  %sub = sub i32 %var.load2, %var.load3
  store i32 %sub, ptr %i.5, align 4
  %var.load4 = load i32, ptr %k.7, align 4
  %add5 = add i32 %var.load4, 1
  store i32 %add5, ptr %k.7, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load6 = load i32, ptr %k.7, align 4
  %var.load7 = load i32, ptr %n.addr, align 4
  %icmp = icmp sgt i32 %var.load6, %var.load7
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load8 = load i32, ptr %f.6, align 4
  ret i32 %var.load8
}

define i32 @main() {
entry:
  %i.10 = alloca i32, align 4
  %n.9 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %n.9)
  store i32 1, ptr %i.10, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.10, align 4
  %call = call i32 @fibonacciIter.3(i32 %var.load)
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %call)
  %var.load1 = load i32, ptr %i.10, align 4
  %add = add i32 %var.load1, 1
  store i32 %add, ptr %i.10, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load2 = load i32, ptr %i.10, align 4
  %var.load3 = load i32, ptr %n.9, align 4
  %icmp = icmp sgt i32 %var.load2, %var.load3
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  store i32 1, ptr %i.10, align 4
  br label %repeat.body4

repeat.body4:                                     ; preds = %repeat.condition10, %repeat.end
  %var.load5 = load i32, ptr %i.10, align 4
  %call6 = call i32 @fibonacciRec.1(i32 %var.load5)
  %printf7 = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %call6)
  %var.load8 = load i32, ptr %i.10, align 4
  %add9 = add i32 %var.load8, 1
  store i32 %add9, ptr %i.10, align 4
  br label %repeat.condition10

repeat.condition10:                               ; preds = %repeat.body4
  %var.load12 = load i32, ptr %i.10, align 4
  %var.load13 = load i32, ptr %n.9, align 4
  %icmp14 = icmp sgt i32 %var.load12, %var.load13
  br i1 %icmp14, label %repeat.end11, label %repeat.body4

repeat.end11:                                     ; preds = %repeat.condition10
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
