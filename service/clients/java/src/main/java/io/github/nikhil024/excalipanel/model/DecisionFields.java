// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Once it's accepted, only its status can change, to `superseded` or `deprecated`. */
public final class DecisionFields extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public DecisionFields author(String value) {
        put("author", value);
        return this;
    }

    public String context() {
        return read("context", String.class);
    }

    public DecisionFields context(String value) {
        put("context", value);
        return this;
    }

    public String date() {
        return read("date", String.class);
    }

    public DecisionFields date(String value) {
        put("date", value);
        return this;
    }

    public String decision() {
        return read("decision", String.class);
    }

    public DecisionFields decision(String value) {
        put("decision", value);
        return this;
    }

    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public DecisionFields decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public DecisionFields diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    public List<String> drafts() {
        return readList("drafts", String.class);
    }

    public DecisionFields drafts(List<String> value) {
        put("drafts", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public DecisionFields links(List<Link> value) {
        put("links", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public DecisionFields notes(String value) {
        put("notes", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public DecisionFields objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public DecisionStatus status() {
        return read("status", DecisionStatus.class);
    }

    public DecisionFields status(DecisionStatus value) {
        put("status", value);
        return this;
    }

    public String summary() {
        return read("summary", String.class);
    }

    public DecisionFields summary(String value) {
        put("summary", value);
        return this;
    }

    /** Along with `accepted`: the accepted decisions that it takes the place of. They become `superseded` in the same step, and are linked. */
    public List<String> supersedes() {
        return readList("supersedes", String.class);
    }

    public DecisionFields supersedes(List<String> value) {
        put("supersedes", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public DecisionFields title(String value) {
        put("title", value);
        return this;
    }
}
