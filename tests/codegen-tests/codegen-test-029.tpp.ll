; ModuleID = 'codegen-test-029.tpp'
source_filename = "codegen-test-029.tpp"

@A.1 = global [20 x i32] zeroinitializer
@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @busca.2(i32 %0) {
entry:
  %i.5 = alloca i32, align 4
  %retorno.4 = alloca i32, align 4
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  store i32 0, ptr %retorno.4, align 4
  store i32 0, ptr %i.5, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.5, align 4
  %array.gep = getelementptr [20 x i32], ptr @A.1, i32 0, i32 %var.load
  %var.load1 = load i32, ptr %array.gep, align 4
  %var.load2 = load i32, ptr %n.addr, align 4
  %icmp = icmp eq i32 %var.load1, %var.load2
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body
  store i32 1, ptr %retorno.4, align 4
  br label %if.end

if.end:                                           ; preds = %if.then, %repeat.body
  %var.load3 = load i32, ptr %i.5, align 4
  %add = add i32 %var.load3, 1
  store i32 %add, ptr %i.5, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %if.end
  %var.load4 = load i32, ptr %i.5, align 4
  %icmp5 = icmp eq i32 %var.load4, 20
  br i1 %icmp5, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load6 = load i32, ptr %retorno.4, align 4
  ret i32 %var.load6
}

define i32 @main() {
entry:
  %n.8 = alloca i32, align 4
  %i.7 = alloca i32, align 4
  store i32 0, ptr %i.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.7, align 4
  %var.load1 = load i32, ptr %i.7, align 4
  %array.gep = getelementptr [20 x i32], ptr @A.1, i32 0, i32 %var.load1
  store i32 %var.load, ptr %array.gep, align 4
  %var.load2 = load i32, ptr %i.7, align 4
  %add = add i32 %var.load2, 1
  store i32 %add, ptr %i.7, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load3 = load i32, ptr %i.7, align 4
  %icmp = icmp eq i32 %var.load3, 20
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %n.8)
  %var.load4 = load i32, ptr %n.8, align 4
  %call = call i32 @busca.2(i32 %var.load4)
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %call)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
