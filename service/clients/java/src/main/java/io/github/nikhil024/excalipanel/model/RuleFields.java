// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Only what's given changes. A new `check` takes the place of the whole one before. An exception that's null is taken away. */
public final class RuleFields extends Thing {
    public AnyRuleCheck check() {
        return read("check", AnyRuleCheck.class);
    }

    public RuleFields check(AnyRuleCheck value) {
        put("check", value);
        return this;
    }

    public Map<String, RuleException> except() {
        return readMap("except", RuleException.class);
    }

    public RuleFields except(Map<String, RuleException> value) {
        put("except", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public RuleFields name(String value) {
        put("name", value);
        return this;
    }

    public Boolean off() {
        return read("off", Boolean.class);
    }

    public RuleFields off(Boolean value) {
        put("off", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public RuleFields order(Double value) {
        put("order", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public RuleFields severity(Severity value) {
        put("severity", value);
        return this;
    }

    public String why() {
        return read("why", String.class);
    }

    public RuleFields why(String value) {
        put("why", value);
        return this;
    }
}
