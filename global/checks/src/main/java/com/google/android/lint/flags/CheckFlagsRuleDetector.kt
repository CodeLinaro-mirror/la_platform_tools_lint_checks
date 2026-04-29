/*
 * Copyright (C) 2025 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

package com.google.android.lint.flags

import com.android.tools.lint.client.api.UElementHandler
import com.android.tools.lint.detector.api.Category
import com.android.tools.lint.detector.api.Detector
import com.android.tools.lint.detector.api.Implementation
import com.android.tools.lint.detector.api.Issue
import com.android.tools.lint.detector.api.JavaContext
import com.android.tools.lint.detector.api.Scope
import com.android.tools.lint.detector.api.Severity
import com.android.tools.lint.detector.api.SourceCodeScanner
import com.intellij.psi.PsiClass
import com.intellij.psi.PsiClassType
import com.intellij.psi.PsiField
import com.intellij.psi.util.InheritanceUtil
import java.util.EnumSet
import org.jetbrains.uast.UAnnotated
import org.jetbrains.uast.UCallExpression
import org.jetbrains.uast.UClass
import org.jetbrains.uast.UElement
import org.jetbrains.uast.UField
import org.jetbrains.uast.visitor.AbstractUastVisitor

/**
 * Lint detector to ensure that any class that uses test flag annotations (@RequiresFlagsEnabled
 * or @RequiresFlagsDisabled) also includes a `CheckFlagsRule`.
 *
 * This check is necessary to ensure that the test flags are properly handled by the test runner.
 */
class CheckFlagsRuleDetector : Detector(), SourceCodeScanner {

    override fun getApplicableUastTypes(): List<Class<out UElement>> = listOf(UClass::class.java)

    override fun createUastHandler(context: JavaContext): UElementHandler =
        object : UElementHandler() {
            override fun visitClass(node: UClass) {
                if (!hasRequiresFlagsAnnotation(node)) {
                    return
                }

                if (!node.hasCheckFlagsRule()) {
                    context.report(
                        ISSUE_MISSING_CHECK_FLAGS_RULE,
                        node,
                        context.getNameLocation(node),
                        "Class `${node.name}` uses @RequiresFlagsEnabled or" +
                            " @RequiresFlagsDisabled and must have a CheckFlagsRule.",
                    )
                }
            }
        }

    private fun hasRequiresFlagsAnnotation(node: UClass): Boolean {
        if (node.hasRequiresFlagsAnnotation()) {
            return true
        }

        return node.methods.any { method -> method.hasRequiresFlagsAnnotation() }
    }

    private fun UAnnotated.hasRequiresFlagsAnnotation(): Boolean {
        return findAnnotation("android.platform.test.annotations.RequiresFlagsEnabled") != null ||
            findAnnotation("android.platform.test.annotations.RequiresFlagsDisabled") != null
    }

    private fun PsiClass.hasCheckFlagsRule(
        visited: MutableSet<PsiClass> = mutableSetOf()
    ): Boolean {
        if (!visited.add(this)) {
            return false
        }

        if (this.fields.any { it.isCheckFlagsRuleField() }) {
            return true
        }

        if (this.fields.filterIsInstance<UField>().any { it.isRuleChainWithCheckFlagsRule() }) {
            return true
        }

        if (
            this.fields.any { field ->
                val fieldClass = (field.type as? PsiClassType)?.resolve()
                fieldClass?.isTestRule() == true && fieldClass.hasCheckFlagsRule(visited)
            }
        ) {
            return true
        }

        return this.supers.any { it.hasCheckFlagsRule(visited) }
    }

    private fun PsiClass.isTestRule(): Boolean {
        return InheritanceUtil.isInheritor(this, "org.junit.rules.TestRule") ||
            InheritanceUtil.isInheritor(this, "org.junit.rules.MethodRule")
    }

    private fun PsiField.isCheckFlagsRuleField(): Boolean {
        return this.type.canonicalText == CHECK_FLAGS_RULE
    }

    private fun UField.isRuleChainWithCheckFlagsRule(): Boolean {
        if (this.type.canonicalText != "org.junit.rules.RuleChain") return false
        val initializer = this.uastInitializer ?: return false
        var found = false
        initializer.accept(
            object : AbstractUastVisitor() {
                override fun visitCallExpression(node: UCallExpression): Boolean {
                    if (
                        node.returnType?.canonicalText == CHECK_FLAGS_RULE ||
                            node.classReference?.resolvedName == "CheckFlagsRule"
                    ) {
                        found = true
                    }
                    return super.visitCallExpression(node)
                }
            }
        )
        return found
    }

    companion object {
        private const val CHECK_FLAGS_RULE = "android.platform.test.flag.junit.CheckFlagsRule"

        private const val EXPLANATION =
            """
            The `@RequiresFlagsEnabled` and `@RequiresFlagsDisabled` annotations
            require a `CheckFlagsRule` to be present in the test class.

            This rule is responsible for checking the state of the specified feature flags and
            skipping the test if the conditions are not met. Without this rule,
            the annotations have no effect, and the test may run in an incorrect environment.

            To fix this, add a `CheckFlagsRule` field annotated with `@Rule` to your test class:
            ```java
            import android.platform.test.flag.junit.CheckFlagsRule;
            import org.junit.Rule;

            public class YourTestClass {
                @Rule
                public final CheckFlagsRule mCheckFlagsRule = new CheckFlagsRule();

                // ... your test methods
            }
            ```
            """
        val ISSUE_MISSING_CHECK_FLAGS_RULE =
            Issue.create(
                id = "MissingCheckFlagsRule",
                briefDescription = "Missing CheckFlagsRule",
                explanation = EXPLANATION,
                category = Category.CORRECTNESS,
                severity = Severity.ERROR,
                implementation =
                    Implementation(
                        CheckFlagsRuleDetector::class.java,
                        EnumSet.of(Scope.JAVA_FILE, Scope.TEST_SOURCES),
                        Scope.JAVA_FILE_SCOPE,
                    ),
            )
    }
}
