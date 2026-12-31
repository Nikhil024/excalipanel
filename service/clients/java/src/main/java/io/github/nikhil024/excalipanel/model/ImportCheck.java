// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What an import does, or would do. */
public final class ImportCheck extends Thing {
    /** What changes in the landscape, field by field. Without a field it's all of a record that comes or goes. */
    public List<FieldChange> changes() {
        return readList("changes", FieldChange.class);
    }

    public ImportCheck changes(List<FieldChange> value) {
        put("changes", value);
        return this;
    }

    public ImportCounts counts() {
        return read("counts", ImportCounts.class);
    }

    public ImportCheck counts(ImportCounts value) {
        put("counts", value);
        return this;
    }

    /** What comes with it, such as what can't be on a diagram any more. */
    public List<String> effects() {
        return readList("effects", String.class);
    }

    public ImportCheck effects(List<String> value) {
        put("effects", value);
        return this;
    }

    /** Whether it can be imported. */
    public Boolean fine() {
        return read("fine", Boolean.class);
    }

    public ImportCheck fine(Boolean value) {
        put("fine", value);
        return this;
    }

    /** It was read as one of IcePanel's, which was only tried with files made for tests. */
    public Boolean fromIcepanel() {
        return read("fromIcepanel", Boolean.class);
    }

    public ImportCheck fromIcepanel(Boolean value) {
        put("fromIcepanel", value);
        return this;
    }

    /** What's wrong. Nothing is imported before it's right. */
    public List<FileIssue> issues() {
        return readList("issues", FileIssue.class);
    }

    public ImportCheck issues(List<FileIssue> value) {
        put("issues", value);
        return this;
    }

    /** What should be looked at. */
    public List<FileIssue> notes() {
        return readList("notes", FileIssue.class);
    }

    public ImportCheck notes(List<FileIssue> value) {
        put("notes", value);
        return this;
    }

    /** Whether all of it is there already, so that nothing would change. */
    public Boolean nothing() {
        return read("nothing", Boolean.class);
    }

    public ImportCheck nothing(Boolean value) {
        put("nothing", value);
        return this;
    }

    /** What's in the file and isn't imported, such as diagrams. */
    public List<LeftOut> skipped() {
        return readList("skipped", LeftOut.class);
    }

    public ImportCheck skipped(List<LeftOut> value) {
        put("skipped", value);
        return this;
    }

    /** Which other tool it was written for: `Structurizr`, `LikeC4` or `Backstage`. */
    public String writtenFor() {
        return read("writtenFor", String.class);
    }

    public ImportCheck writtenFor(String value) {
        put("writtenFor", value);
        return this;
    }
}
