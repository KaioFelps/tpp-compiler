; ModuleID = 'codegen-test-020.tpp'
source_filename = "codegen-test-020.tpp"

@a.1 = global i32 0
@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %b.3 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr @a.1)
  %var.load = load i32, ptr @a.1, align 4
  %icmp = icmp sge i32 %var.load, 5
  br i1 %icmp, label %logic.rhs, label %logic.end

logic.rhs:                                        ; preds = %entry
  %var.load1 = load i32, ptr @a.1, align 4
  %icmp2 = icmp sle i32 %var.load1, 20
  br label %logic.end

logic.end:                                        ; preds = %logic.rhs, %entry
  %logic.result = phi i1 [ false, %entry ], [ %icmp2, %logic.rhs ]
  br i1 %logic.result, label %if.then, label %if.else

if.then:                                          ; preds = %logic.end
  store i32 50, ptr %b.3, align 4
  br label %if.end

if.else:                                          ; preds = %logic.end
  store i32 100, ptr %b.3, align 4
  br label %if.end

if.end:                                           ; preds = %if.else, %if.then
  %var.load3 = load i32, ptr %b.3, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load3)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
