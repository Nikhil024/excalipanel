// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class SayReview extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public SayReview id(String value) {
        put("id", value);
        return this;
    }

    /** The `revision` of the proposal that was looked at, as in `reviewed.draft` of the proposal. If it was changed since, nothing is said. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public SayReview revision(Long value) {
        put("revision", value);
        return this;
    }

    /** Markdown. It can only be left out with an approval. */
    public String text() {
        return read("text", String.class);
    }

    public SayReview text(String value) {
        put("text", value);
        return this;
    }

    /** An approval of a program is shown, but it doesn't count: only people approve. */
    public ReviewVerdict verdict() {
        return read("verdict", ReviewVerdict.class);
    }

    public SayReview verdict(ReviewVerdict value) {
        put("verdict", value);
        return this;
    }
}
