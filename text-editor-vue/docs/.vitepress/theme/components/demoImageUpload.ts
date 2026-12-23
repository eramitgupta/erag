import type { ImagesUploadHandler } from '@erag/text-editor-vue';

/**
 * Stands in for a server in the live demos. It shows the upload progress,
 * then returns an address for the chosen image that works in this tab only.
 */
export const demoImageUpload: ImagesUploadHandler = (blobInfo, progress) =>
    new Promise((resolve) => {
        let percent = 0;
        const timer = setInterval(() => {
            percent += 25;
            progress(percent);

            if (percent >= 100) {
                clearInterval(timer);
                resolve(URL.createObjectURL(blobInfo.blob()));
            }
        }, 150);
    });
