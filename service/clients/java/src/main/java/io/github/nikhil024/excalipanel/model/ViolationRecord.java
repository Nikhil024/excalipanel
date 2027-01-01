// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that isn't as a rule wants it. It's told once it's so, and with `.deleted` once it isn't any more. */
public final class ViolationRecord extends Thing {
    /** The same for as long as it's about the same. */
    public String id() {
        return read("id", String.class);
    }

    public ViolationRecord id(String value) {
        put("id", value);
        return this;
    }

    /** What the rule is called, and why it's there. */
    public String name() {
        return read("name", String.class);
    }

    public ViolationRecord name(String value) {
        put("name", value);
        return this;
    }

    public List<NamedObject> objects() {
        return readList("objects", NamedObject.class);
    }

    public ViolationRecord objects(List<NamedObject> value) {
        put("objects", value);
        return this;
    }

    public String rule() {
        return read("rule", String.class);
    }

    public ViolationRecord rule(String value) {
        put("rule", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public ViolationRecord severity(Severity value) {
        put("severity", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public ViolationRecord text(String value) {
        put("text", value);
        return this;
    }

    /** `broken`, or with `.deleted` why it isn't told any more: `kept`, `left` as somebody said why it may be so, or `unchecked` as the rule is gone or off. */
    public String what() {
        return read("what", String.class);
    }

    public ViolationRecord what(String value) {
        put("what", value);
        return this;
    }

    public String why() {
        return read("why", String.class);
    }

    public ViolationRecord why(String value) {
        put("why", value);
        return this;
    }
}
