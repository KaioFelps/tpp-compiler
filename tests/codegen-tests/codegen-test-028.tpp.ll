; ModuleID = 'codegen-test-028.tpp'
source_filename = "codegen-test-028.tpp"

@T.1 = global i32 4
@V1.2 = global [4 x i32] zeroinitializer

define i32 @somavet.3(ptr %0, i32 %1) {
entry:
  %i.7 = alloca i32, align 4
  %result.6 = alloca i32, align 4
  %tam.addr = alloca i32, align 4
  store i32 %1, ptr %tam.addr, align 4
  store i32 0, ptr %result.6, align 4
  store i32 0, ptr %i.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %result.6, align 4
  %var.load1 = load i32, ptr %i.7, align 4
  %array.param.gep = getelementptr i32, ptr %0, i32 %var.load1
  %var.load2 = load i32, ptr %array.param.gep, align 4
  %add = add i32 %var.load, %var.load2
  store i32 %add, ptr %result.6, align 4
  %var.load3 = load i32, ptr %i.7, align 4
  %add4 = add i32 %var.load3, 1
  store i32 %add4, ptr %i.7, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load5 = load i32, ptr %i.7, align 4
  %var.load6 = load i32, ptr %tam.addr, align 4
  %sub = sub i32 %var.load6, 1
  %icmp = icmp eq i32 %var.load5, %sub
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load7 = load i32, ptr %result.6, align 4
  ret i32 %var.load7
}

define i32 @main() {
entry:
  %x.9 = alloca i32, align 4
  %var.load = load i32, ptr @T.1, align 4
  %call = call i32 @somavet.3(ptr @V1.2, i32 %var.load)
  store i32 %call, ptr %x.9, align 4
  ret i32 0
}
