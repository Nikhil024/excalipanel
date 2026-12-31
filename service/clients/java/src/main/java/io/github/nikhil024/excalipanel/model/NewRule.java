// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewRule extends Thing {
    public AnyRuleCheck check() {
        return read("check", AnyRuleCheck.class);
    }

    public NewRule check(AnyRuleCheck value) {
        put("check", value);
        return this;
    }

    public Map<String, RuleException> except() {
        return readMap("except", RuleException.class);
    }

    public NewRule except(Map<String, RuleException> value) {
        put("except", value);
        return this;
    }

    /** Up to 64 letters, digits, `-` and `_`. One is made up without it. */
    public String id() {
        return read("id", String.class);
    }

    public NewRule id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewRule name(String value) {
        put("name", value);
        return this;
    }

    public Boolean off() {
        return read("off", Boolean.class);
    }

    public NewRule off(Boolean value) {
        put("off", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public NewRule order(Double value) {
        put("order", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public NewRule severity(Severity value) {
        put("severity", value);
        return this;
    }

    public String why() {
        return read("why", String.class);
    }

    public NewRule why(String value) {
        put("why", value);
        return this;
    }
}
