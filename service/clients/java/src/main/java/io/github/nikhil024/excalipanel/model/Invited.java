// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What came of inviting one address. */
public final class Invited extends Thing {
    /** Where it can be taken, if there's no mail to tell it, so that it can be passed on by hand. */
    public String address() {
        return read("address", String.class);
    }

    public Invited address(String value) {
        put("address", value);
        return this;
    }

    public String email() {
        return read("email", String.class);
    }

    public Invited email(String value) {
        put("email", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Invited id(String value) {
        put("id", value);
        return this;
    }

    /** `invited`, or why not: `member`, `bad-address`, `too-many`, or for a key `invited-as-admin`, as somebody else did that and it stays. */
    public String outcome() {
        return read("outcome", String.class);
    }

    public Invited outcome(String value) {
        put("outcome", value);
        return this;
    }
}
