// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that isn't as a rule wants it. It's worked out from the model by fixed rules, so asking again gives the same. */
public final class Breach extends Thing {
    public List<String> connections() {
        return readList("connections", String.class);
    }

    public Breach connections(List<String> value) {
        put("connections", value);
        return this;
    }

    /** Stays the same for as long as it's about the same. */
    public String key() {
        return read("key", String.class);
    }

    public Breach key(String value) {
        put("key", value);
        return this;
    }

    /** Why it's left as it is. */
    public RuleException left() {
        return read("left", RuleException.class);
    }

    public Breach left(RuleException value) {
        put("left", value);
        return this;
    }

    /** What the rule is called. */
    public String name() {
        return read("name", String.class);
    }

    public Breach name(String value) {
        put("name", value);
        return this;
    }

    public List<RuleObject> objects() {
        return readList("objects", RuleObject.class);
    }

    public Breach objects(List<RuleObject> value) {
        put("objects", value);
        return this;
    }

    public String rule() {
        return read("rule", String.class);
    }

    public Breach rule(String value) {
        put("rule", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public Breach severity(Severity value) {
        put("severity", value);
        return this;
    }

    /** In one line. */
    public String title() {
        return read("title", String.class);
    }

    public Breach title(String value) {
        put("title", value);
        return this;
    }

    /** Why the rule is there. */
    public String why() {
        return read("why", String.class);
    }

    public Breach why(String value) {
        put("why", value);
        return this;
    }
}
