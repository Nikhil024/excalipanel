// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Whose a task is, and until when. */
public final class NewTask extends Thing {
    /** Such as 2027-01-31. */
    public String day() {
        return read("day", String.class);
    }

    public NewTask day(String value) {
        put("day", value);
        return this;
    }

    /** Somebody who may look at the landscape. Without it it's nobody's yet. */
    public String to() {
        return read("to", String.class);
    }

    public NewTask to(String value) {
        put("to", value);
        return this;
    }
}
