// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A rule with its id. */
public final class LandscapeRule extends Thing {
    public AnyRuleCheck check() {
        return read("check", AnyRuleCheck.class);
    }

    public LandscapeRule check(AnyRuleCheck value) {
        put("check", value);
        return this;
    }

    /** What's left as it is: objects and connections by their ids, and files by globs. */
    public Map<String, RuleException> except() {
        return readMap("except", RuleException.class);
    }

    public LandscapeRule except(Map<String, RuleException> value) {
        put("except", value);
        return this;
    }

    /** The collection that it was taken from, and which of that it is, as in `basics/owner`. */
    public String from() {
        return read("from", String.class);
    }

    public LandscapeRule from(String value) {
        put("from", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public LandscapeRule id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeRule name(String value) {
        put("name", value);
        return this;
    }

    public Boolean off() {
        return read("off", Boolean.class);
    }

    public LandscapeRule off(Boolean value) {
        put("off", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public LandscapeRule order(Double value) {
        put("order", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public LandscapeRule severity(Severity value) {
        put("severity", value);
        return this;
    }

    /** Why it's there. Whoever breaks it reads this. */
    public String why() {
        return read("why", String.class);
    }

    public LandscapeRule why(String value) {
        put("why", value);
        return this;
    }
}
