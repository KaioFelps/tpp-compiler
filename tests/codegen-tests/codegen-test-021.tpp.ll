; ModuleID = 'codegen-test-021.tpp'
source_filename = "codegen-test-021.tpp"

@ano.1 = global i32 0
@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @modulo.2(i32 %0, i32 %1) {
entry:
  %numerador.addr = alloca i32, align 4
  store i32 %0, ptr %numerador.addr, align 4
  %denominador.addr = alloca i32, align 4
  store i32 %1, ptr %denominador.addr, align 4
  %var.load = load i32, ptr %numerador.addr, align 4
  %var.load1 = load i32, ptr %denominador.addr, align 4
  %icmp = icmp slt i32 %var.load, %var.load1
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %entry
  %var.load2 = load i32, ptr %numerador.addr, align 4
  ret i32 %var.load2

if.end:                                           ; preds = %entry
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %if.end
  %var.load3 = load i32, ptr %numerador.addr, align 4
  %var.load4 = load i32, ptr %denominador.addr, align 4
  %sub = sub i32 %var.load3, %var.load4
  store i32 %sub, ptr %numerador.addr, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load5 = load i32, ptr %numerador.addr, align 4
  %var.load6 = load i32, ptr %denominador.addr, align 4
  %icmp7 = icmp sle i32 %var.load5, %var.load6
  br i1 %icmp7, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load8 = load i32, ptr %numerador.addr, align 4
  ret i32 %var.load8
}

define i32 @main() {
entry:
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr @ano.1)
  %var.load = load i32, ptr @ano.1, align 4
  %call = call i32 @modulo.2(i32 %var.load, i32 400)
  %icmp = icmp eq i32 %call, 0
  br i1 %icmp, label %logic.end, label %logic.rhs

logic.rhs:                                        ; preds = %entry
  %var.load1 = load i32, ptr @ano.1, align 4
  %call2 = call i32 @modulo.2(i32 %var.load1, i32 4)
  %icmp3 = icmp eq i32 %call2, 0
  br label %logic.end

logic.end:                                        ; preds = %logic.rhs, %entry
  %logic.result = phi i1 [ true, %entry ], [ %icmp3, %logic.rhs ]
  br i1 %logic.result, label %logic.rhs4, label %logic.end5

logic.rhs4:                                       ; preds = %logic.end
  %var.load6 = load i32, ptr @ano.1, align 4
  %call7 = call i32 @modulo.2(i32 %var.load6, i32 100)
  %icmp8 = icmp eq i32 %call7, 0
  %not = xor i1 %icmp8, true
  br label %logic.end5

logic.end5:                                       ; preds = %logic.rhs4, %logic.end
  %logic.result9 = phi i1 [ false, %logic.end ], [ %not, %logic.rhs4 ]
  br i1 %logic.result9, label %if.then, label %if.end

if.then:                                          ; preds = %logic.end5
  %var.load10 = load i32, ptr @ano.1, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load10)
  %printf11 = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 1)
  br label %if.end

if.end:                                           ; preds = %if.then, %logic.end5
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
