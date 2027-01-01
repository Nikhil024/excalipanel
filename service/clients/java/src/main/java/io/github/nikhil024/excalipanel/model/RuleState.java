// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How a rule came out. */
public final class RuleState extends Thing {
    /** How often it's broken, without what's left as it is. */
    public Long broken() {
        return read("broken", Long.class);
    }

    public RuleState broken(Long value) {
        put("broken", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public RuleState name(String value) {
        put("name", value);
        return this;
    }

    /** Why it can't be told. */
    public String problem() {
        return read("problem", String.class);
    }

    public RuleState problem(String value) {
        put("problem", value);
        return this;
    }

    public String rule() {
        return read("rule", String.class);
    }

    public RuleState rule(String value) {
        put("rule", value);
        return this;
    }

    /** `kept`, `broken`, `off`, `unclear`, or `no-code` for a rule about files, which a server has none of. */
    public String state() {
        return read("state", String.class);
    }

    public RuleState state(String value) {
        put("state", value);
        return this;
    }
}
