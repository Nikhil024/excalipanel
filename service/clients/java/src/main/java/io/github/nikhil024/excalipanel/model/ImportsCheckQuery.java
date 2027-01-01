// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What imports.check can be asked with. */
public final class ImportsCheckQuery extends Thing {
    /** What to do with what's there already. It's updated if nothing is said. */
    public KnownWord known() {
        return read("known", KnownWord.class);
    }

    public ImportsCheckQuery known(KnownWord value) {
        put("known", value);
        return this;
    }

    /** What becomes of what's no longer in it. It stays if nothing is said. Only for models that are written by hand. */
    public RestWord rest() {
        return read("rest", RestWord.class);
    }

    public ImportsCheckQuery rest(RestWord value) {
        put("rest", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ImportsCheckQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
