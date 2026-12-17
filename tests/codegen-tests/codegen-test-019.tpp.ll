; ModuleID = 'codegen-test-019.tpp'
source_filename = "codegen-test-019.tpp"

@a.1 = global i32 0

define i32 @main() {
entry:
  %b.3 = alloca i32, align 4
  store i32 10, ptr @a.1, align 4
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
  ret i32 %var.load3
}
